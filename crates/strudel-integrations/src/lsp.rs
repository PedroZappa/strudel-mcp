//! Adapter over `strudel-lsp-server` using stdio LSP framing.

use std::{collections::HashMap, process::Stdio, time::Duration};

use serde_json::{Value, json};
use strudel_core::{
    AnalysisRequest, BoxFuture, CodeActionInfo, CodeActionOutcome, CompletionItem,
    CompletionOutcome, Diagnostic, DiagnosticSource, Explanation, IntegrationError,
    LanguageAnalyzer, Severity, SourceLocation, SourceRange, SymbolInfo, SymbolOutcome,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::Mutex,
    time::timeout,
};
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

struct Inner {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
    capabilities: Value,
    diagnostics: HashMap<String, Vec<Diagnostic>>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

impl Inner {
    async fn send(&mut self, message: &Value) -> Result<(), IntegrationError> {
        let body = serde_json::to_vec(message)
            .map_err(|error| IntegrationError::Internal(format!("LSP request: {error}")))?;
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        let write_error = |error: std::io::Error| IntegrationError::BackendFailed {
            backend: "lsp".to_owned(),
            reason: format!("write: {error}"),
        };
        self.stdin
            .write_all(header.as_bytes())
            .await
            .map_err(write_error)?;
        self.stdin.write_all(&body).await.map_err(write_error)?;
        self.stdin.flush().await.map_err(write_error)?;
        Ok(())
    }

    async fn read(&mut self) -> Result<Value, IntegrationError> {
        let mut length = None;
        loop {
            let mut line = String::new();
            let read = timeout(REQUEST_TIMEOUT, self.stdout.read_line(&mut line))
                .await
                .map_err(|_| backend_failed("read timed out"))?
                .map_err(|error| backend_failed(&format!("read: {error}")))?;
            if read == 0 {
                return Err(IntegrationError::BackendUnavailable {
                    backend: "lsp".to_owned(),
                    reason: "server exited".to_owned(),
                });
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                break;
            }
            if let Some(value) = trimmed.strip_prefix("Content-Length:") {
                let parsed = value
                    .trim()
                    .parse::<usize>()
                    .map_err(|error| backend_failed(&format!("invalid Content-Length: {error}")))?;
                if parsed > MAX_RESPONSE_BYTES {
                    return Err(backend_failed(&format!(
                        "Content-Length {parsed} exceeds the {MAX_RESPONSE_BYTES} byte limit"
                    )));
                }
                length = Some(parsed);
            }
        }
        let length = length.ok_or_else(|| backend_failed("missing Content-Length"))?;
        let mut body = vec![0u8; length];
        self.stdout
            .read_exact(&mut body)
            .await
            .map_err(|error| backend_failed(&format!("read body: {error}")))?;
        serde_json::from_slice(&body)
            .map_err(|error| backend_failed(&format!("invalid LSP JSON: {error}")))
    }

    async fn call(&mut self, method: &str, params: Value) -> Result<Value, IntegrationError> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        }))
        .await?;
        loop {
            let message = self.read().await?;
            if message["method"].as_str() == Some("textDocument/publishDiagnostics") {
                self.store_diagnostics(&message["params"]);
            }
            if message["id"].as_i64() == Some(id) {
                if let Some(error) = message.get("error") {
                    return Err(map_lsp_error(error));
                }
                return message.get("result").cloned().ok_or_else(|| {
                    backend_failed(&format!(
                        "LSP response to {method} missing 'result' or 'error'"
                    ))
                });
            }
        }
    }

    async fn notify(&mut self, method: &str, params: Value) -> Result<(), IntegrationError> {
        self.send(&json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        }))
        .await
    }

    fn store_diagnostics(&mut self, params: &Value) {
        let Some(uri) = params["uri"].as_str() else {
            eprintln!("warning: LSP publishDiagnostics notification missing 'uri': {params}");
            return;
        };
        let Some(items) = params["diagnostics"].as_array() else {
            eprintln!(
                "warning: LSP publishDiagnostics for {uri} missing 'diagnostics' array: {params}"
            );
            return;
        };
        self.diagnostics
            .insert(uri.to_owned(), items.iter().map(map_diagnostic).collect());
    }

    async fn wait_for_diagnostics(
        &mut self,
        uri: &str,
    ) -> Result<Vec<Diagnostic>, IntegrationError> {
        timeout(REQUEST_TIMEOUT, async {
            loop {
                let message = self.read().await?;
                if message["method"].as_str() == Some("textDocument/publishDiagnostics") {
                    self.store_diagnostics(&message["params"]);
                    if let Some(items) = self.diagnostics.get(uri) {
                        return Ok(items.clone());
                    }
                }
            }
        })
        .await
        .map_err(|_| backend_failed(&format!("timed out waiting for push diagnostics for {uri}")))?
    }

    fn clear_diagnostics(&mut self, uri: &str) {
        self.diagnostics.remove(uri);
    }

    async fn open(&mut self, request: &AnalysisRequest) -> Result<(), IntegrationError> {
        self.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": request.uri,
                    "languageId": "strudel",
                    "version": request.version,
                    "text": request.source,
                }
            }),
        )
        .await
    }

    async fn close(&mut self, uri: &str) -> Result<(), IntegrationError> {
        self.notify(
            "textDocument/didClose",
            json!({"textDocument": {"uri": uri}}),
        )
        .await
        .map_err(|error| backend_failed(&format!("failed to close {uri}: {error}")))
    }

    fn position(request: &AnalysisRequest) -> Value {
        match request.position {
            Some(position) => json!({
                "line": position.line,
                "character": position.utf16_column,
            }),
            None => json!({"line": 0, "character": 0}),
        }
    }
}

/// Language analyzer backed by the pinned stdio LSP binary.
pub struct LspAdapter {
    inner: Mutex<Inner>,
}

impl LspAdapter {
    /// Spawn the server and complete the LSP initialize handshake.
    pub async fn new(command: &str) -> Result<Self, IntegrationError> {
        let mut child = Command::new(command)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| {
                IntegrationError::unavailable("lsp", format!("cannot start server: {error}"))
            })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| IntegrationError::unavailable("lsp", "no stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| IntegrationError::unavailable("lsp", "no stdout"))?;
        let mut inner = Inner {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
            capabilities: Value::Null,
            diagnostics: HashMap::new(),
        };
        let result = inner
            .call(
                "initialize",
                json!({
                    "processId": null,
                    "rootUri": null,
                    "capabilities": {
                        "textDocument": { "diagnostic": {} }
                    },
                    "clientInfo": {"name": "strudel-mcp", "version": "0.1.0"},
                    "workspaceFolders": null,
                }),
            )
            .await?;
        inner.capabilities = result
            .get("capabilities")
            .cloned()
            .ok_or_else(|| backend_failed("LSP initialize response missing 'capabilities'"))?;
        inner.notify("initialized", json!({})).await?;
        Ok(Self {
            inner: Mutex::new(inner),
        })
    }
}

impl LanguageAnalyzer for LspAdapter {
    fn diagnostics<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<Vec<Diagnostic>, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            inner.clear_diagnostics(&request.uri);
            inner.open(request).await?;
            let pull = inner.capabilities.get("diagnosticProvider").is_some();
            if pull {
                let result = inner
                    .call(
                        "textDocument/diagnostic",
                        json!({"textDocument": {"uri": request.uri}}),
                    )
                    .await;
                let close = inner.close(&request.uri).await;
                let result = result?;
                close?;
                if result["kind"] == "unchanged" {
                    return Ok(Vec::new());
                }
                let items = result["items"].as_array().ok_or_else(|| {
                    backend_failed("pull diagnostics response missing 'items' array")
                })?;
                Ok(items.iter().map(map_diagnostic).collect())
            } else {
                let result = inner.wait_for_diagnostics(&request.uri).await;
                let close = inner.close(&request.uri).await;
                push_diagnostics_result(result, close)
            }
        })
    }

    fn explain<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<Vec<Explanation>, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            let hover = inner.capabilities.get("hoverProvider").is_some();
            let signatures = inner.capabilities.get("signatureHelpProvider").is_some();
            if !hover && !signatures {
                return Err(IntegrationError::unsupported(
                    "explain",
                    "server advertises neither hover nor signature help",
                ));
            }
            inner.open(request).await?;
            let position = Inner::position(request);
            let mut explanations = Vec::new();
            if hover {
                let result = inner
                    .call(
                        "textDocument/hover",
                        json!({"textDocument": {"uri": request.uri}, "position": position}),
                    )
                    .await;
                match result {
                    Ok(result) => {
                        if let Some(detail) = hover_text(&result) {
                            explanations.push(Explanation {
                                title: "Hover".to_owned(),
                                detail,
                                range: request.position.map(|position| strudel_core::SourceRange {
                                    start: position,
                                    end: position,
                                }),
                                doc_ids: Vec::new(),
                            });
                        }
                    }
                    Err(error) => return Err(with_method(error, "textDocument/hover")),
                }
            }
            if signatures {
                let result = inner
                    .call(
                        "textDocument/signatureHelp",
                        json!({"textDocument": {"uri": request.uri}, "position": position}),
                    )
                    .await;
                match result {
                    Ok(result) => {
                        if let Some(signature) =
                            result["signatures"].as_array().and_then(|v| v.first())
                        {
                            explanations.push(Explanation {
                                title: "Signature".to_owned(),
                                detail: signature_text(signature),
                                range: None,
                                doc_ids: Vec::new(),
                            });
                        }
                    }
                    Err(error) => return Err(with_method(error, "textDocument/signatureHelp")),
                }
            }
            inner.close(&request.uri).await?;
            Ok(explanations)
        })
    }

    fn complete<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<CompletionOutcome, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            if inner.capabilities.get("completionProvider").is_none() {
                return Err(IntegrationError::unsupported(
                    "complete",
                    "server does not advertise completionProvider",
                ));
            }
            inner.open(request).await?;
            let result = inner
                .call(
                    "textDocument/completion",
                    json!({
                        "textDocument": {"uri": request.uri},
                        "position": Inner::position(request),
                    }),
                )
                .await;
            let close = inner.close(&request.uri).await;
            let result = result?;
            close?;
            let raw = if let Some(items) = result.as_array() {
                items
            } else if let Some(items) = result["items"].as_array() {
                items
            } else {
                return Err(backend_failed("completion response missing 'items' array"));
            };
            let limit = self.max_items();
            let truncated = raw.len() > limit;
            let items = raw
                .iter()
                .take(limit)
                .map(|item| CompletionItem {
                    label: item["label"]
                        .as_str()
                        .unwrap_or("unnamed completion")
                        .to_owned(),
                    kind: item["kind"]
                        .as_u64()
                        .map(|kind| completion_kind(kind).to_owned()),
                    detail: item["detail"].as_str().map(str::to_owned),
                    documentation: item.get("documentation").and_then(hover_text),
                    deprecated: item["deprecated"].as_bool().unwrap_or(false),
                    replacement: item["textEdit"]["range"].as_object().and_then(map_range),
                })
                .collect();
            Ok(CompletionOutcome {
                items,
                truncated,
                is_incomplete: result["isIncomplete"].as_bool().unwrap_or(false),
            })
        })
    }

    fn document_symbols<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<SymbolOutcome, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            if inner.capabilities.get("documentSymbolProvider").is_none() {
                return Err(IntegrationError::unsupported(
                    "document_symbols",
                    "server does not advertise documentSymbolProvider",
                ));
            }
            inner.open(request).await?;
            let result = inner
                .call(
                    "textDocument/documentSymbol",
                    json!({"textDocument": {"uri": request.uri}}),
                )
                .await;
            let close = inner.close(&request.uri).await;
            let result = result?;
            close?;
            let raw = result
                .as_array()
                .ok_or_else(|| backend_failed("documentSymbol response missing symbol array"))?;
            let limit = self.max_items();
            let mut symbols = Vec::new();
            let mut truncated = false;
            collect_symbols(raw, 0, limit, &mut symbols, &mut truncated);
            Ok(SymbolOutcome { symbols, truncated })
        })
    }

    fn code_actions<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<CodeActionOutcome, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            if inner.capabilities.get("codeActionProvider").is_none() {
                return Err(IntegrationError::unsupported(
                    "code_actions",
                    "server does not advertise codeActionProvider",
                ));
            }
            inner.open(request).await?;
            let position = Inner::position(request);
            let result = inner
                .call(
                    "textDocument/codeAction",
                    json!({
                        "textDocument": {"uri": request.uri},
                        "range": {"start": position, "end": position},
                        "context": {"diagnostics": []},
                    }),
                )
                .await;
            let close = inner.close(&request.uri).await;
            let result = result?;
            close?;
            let raw = result
                .as_array()
                .ok_or_else(|| backend_failed("codeAction response missing action array"))?;
            let limit = self.max_items();
            let truncated = raw.len() > limit;
            let actions = raw
                .iter()
                .take(limit)
                .map(|item| CodeActionInfo {
                    title: item["title"]
                        .as_str()
                        .unwrap_or("unnamed code action")
                        .to_owned(),
                    kind: item["kind"].as_str().map(str::to_owned),
                    diagnostics: item["diagnostics"]
                        .as_array()
                        .map(|items| {
                            items
                                .iter()
                                .map(|d| d["message"].as_str().unwrap_or("diagnostic").to_owned())
                                .collect()
                        })
                        .unwrap_or_default(),
                    edit_count: edit_count(item),
                })
                .collect();
            Ok(CodeActionOutcome { actions, truncated })
        })
    }
}

impl LspAdapter {
    fn max_items(&self) -> usize {
        // Bounded by the existing search ceiling; no extra config knob needed.
        50
    }
}

fn map_range(value: &serde_json::Map<String, Value>) -> Option<SourceRange> {
    Some(SourceRange {
        start: SourceLocation {
            line: value["start"]["line"].as_u64()? as u32,
            utf16_column: value["start"]["character"].as_u64()? as u32,
        },
        end: SourceLocation {
            line: value["end"]["line"].as_u64()? as u32,
            utf16_column: value["end"]["character"].as_u64()? as u32,
        },
    })
}

fn completion_kind(kind: u64) -> &'static str {
    match kind {
        1 => "text",
        2 => "method",
        3 => "function",
        4 => "constructor",
        5 => "field",
        6 => "variable",
        7 => "class",
        9 => "property",
        10 => "unit",
        11 => "value",
        12 => "enum",
        13 => "keyword",
        14 => "snippet",
        15 => "color",
        16 => "file",
        17 => "reference",
        18 => "folder",
        19 => "enum_member",
        20 => "constant",
        21 => "struct",
        22 => "event",
        23 => "operator",
        24 => "type_parameter",
        _ => "unknown",
    }
}

fn symbol_kind(kind: u64) -> &'static str {
    match kind {
        1 => "file",
        2 => "module",
        3 => "namespace",
        4 => "package",
        5 => "class",
        6 => "method",
        7 => "property",
        8 => "field",
        9 => "constructor",
        10 => "enum",
        11 => "interface",
        12 => "function",
        13 => "variable",
        14 => "constant",
        15 => "string",
        16 => "number",
        17 => "boolean",
        18 => "array",
        19 => "object",
        20 => "key",
        21 => "null",
        22 => "enum_member",
        23 => "struct",
        24 => "event",
        25 => "operator",
        26 => "type_parameter",
        _ => "unknown",
    }
}

fn collect_symbols(
    items: &[Value],
    depth: u32,
    limit: usize,
    out: &mut Vec<SymbolInfo>,
    truncated: &mut bool,
) {
    for item in items {
        if out.len() >= limit {
            *truncated = true;
            return;
        }
        out.push(SymbolInfo {
            name: item["name"].as_str().unwrap_or("unnamed symbol").to_owned(),
            kind: item["kind"]
                .as_u64()
                .map(|kind| symbol_kind(kind).to_owned())
                .unwrap_or_else(|| "unknown".to_owned()),
            depth,
            range: item["range"].as_object().and_then(map_range),
            selection_range: item["selectionRange"].as_object().and_then(map_range),
        });
        if let Some(children) = item["children"].as_array() {
            collect_symbols(children, depth + 1, limit, out, truncated);
        }
    }
}

fn edit_count(action: &Value) -> usize {
    let changes = action["edit"]["changes"]
        .as_object()
        .map(|map| map.values().filter_map(Value::as_array).count())
        .unwrap_or(0);
    let document_changes = action["edit"]["documentChanges"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    changes + document_changes
}

/// Reported when the Node runtime or LSP package is unavailable.
pub struct UnavailableLanguageAnalyzer {
    reason: String,
}

impl UnavailableLanguageAnalyzer {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl LanguageAnalyzer for UnavailableLanguageAnalyzer {
    fn diagnostics<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<Vec<Diagnostic>, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }

    fn explain<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<Vec<Explanation>, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }

    fn complete<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<CompletionOutcome, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }

    fn document_symbols<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<SymbolOutcome, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }

    fn code_actions<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<CodeActionOutcome, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }
}

fn unavailable(reason: &str) -> IntegrationError {
    IntegrationError::unavailable("lsp", reason)
}

fn backend_failed(reason: &str) -> IntegrationError {
    IntegrationError::BackendFailed {
        backend: "lsp".to_owned(),
        reason: reason.to_owned(),
    }
}

fn map_lsp_error(error: &Value) -> IntegrationError {
    let code = error["code"].as_i64().unwrap_or(-32603);
    let message = error["message"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("LSP request failed: {error}"));
    if code == -32601 {
        IntegrationError::unsupported("lsp", message)
    } else {
        backend_failed(&message)
    }
}

fn with_method(error: IntegrationError, method: &str) -> IntegrationError {
    match error {
        IntegrationError::BackendFailed { backend, reason } => IntegrationError::BackendFailed {
            backend,
            reason: format!("{method}: {reason}"),
        },
        IntegrationError::Unsupported { capability, reason } => IntegrationError::Unsupported {
            capability,
            reason: format!("{method}: {reason}"),
        },
        other => other,
    }
}

fn map_diagnostic(item: &Value) -> Diagnostic {
    let severity = match item["severity"].as_u64() {
        Some(1) => Severity::Error,
        Some(2) => Severity::Warning,
        Some(3) => Severity::Information,
        Some(4) => Severity::Hint,
        _ => Severity::Hint,
    };
    let source = match item["source"].as_str() {
        Some("strudel-mini") => DiagnosticSource::StrudelMini,
        Some("strudel") => DiagnosticSource::Strudel,
        _ => DiagnosticSource::Backend,
    };
    let range = item.get("range").and_then(|range| {
        let start = range["start"].as_object()?;
        let end = range["end"].as_object()?;
        Some(strudel_core::SourceRange {
            start: strudel_core::SourceLocation {
                line: start.get("line")?.as_u64()? as u32,
                utf16_column: start.get("character")?.as_u64()? as u32,
            },
            end: strudel_core::SourceLocation {
                line: end.get("line")?.as_u64()? as u32,
                utf16_column: end.get("character")?.as_u64()? as u32,
            },
        })
    });
    Diagnostic {
        severity,
        code: item["code"]
            .as_str()
            .or_else(|| item["code"].as_number().map(|_| "diagnostic"))
            .unwrap_or("diagnostic")
            .to_owned(),
        message: item["message"]
            .as_str()
            .unwrap_or("Language server reported a diagnostic without a message")
            .to_owned(),
        source,
        range,
    }
}

fn hover_text(result: &Value) -> Option<String> {
    let contents = result.get("contents")?;
    match contents {
        Value::String(text) => Some(text.clone()),
        Value::Object(map) => map.get("value").and_then(Value::as_str).map(str::to_owned),
        Value::Array(items) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(text) => Some(text.clone()),
                Value::Object(map) => map.get("value").and_then(Value::as_str).map(str::to_owned),
                _ => None,
            })
            .reduce(|mut all, next| {
                all.push('\n');
                all.push_str(&next);
                all
            }),
        _ => None,
    }
}

fn signature_text(signature: &Value) -> String {
    let mut text = signature["label"]
        .as_str()
        .unwrap_or("signature")
        .to_owned();
    if let Some(documentation) = signature.get("documentation")
        && let Some(value) = hover_text(&json!({"contents": documentation}))
    {
        text.push_str("\n\n");
        text.push_str(&value);
    }
    text
}

/// Combine a push-diagnostics result with its close acknowledgement without
/// discarding the diagnostics (regression for `result?; Ok(Vec::new())`).
fn push_diagnostics_result(
    result: Result<Vec<strudel_core::Diagnostic>, IntegrationError>,
    close: Result<(), IntegrationError>,
) -> Result<Vec<strudel_core::Diagnostic>, IntegrationError> {
    let diagnostics = result?;
    close?;
    Ok(diagnostics)
}

#[cfg(test)]
mod push_diagnostics_tests {
    use strudel_core::{Diagnostic, DiagnosticSource, Severity, SourceLocation, SourceRange};

    use super::push_diagnostics_result;

    #[test]
    fn push_diagnostics_are_returned_not_discarded() {
        let diagnostic = Diagnostic {
            severity: Severity::Information,
            code: "unknown-global".to_owned(),
            message: "invalid source".to_owned(),
            source: DiagnosticSource::Backend,
            range: Some(SourceRange {
                start: SourceLocation {
                    line: 0,
                    utf16_column: 0,
                },
                end: SourceLocation {
                    line: 0,
                    utf16_column: 1,
                },
            }),
        };
        let result = push_diagnostics_result(Ok(vec![diagnostic]), Ok(())).expect("diagnostics");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].code, "unknown-global");
    }
}
