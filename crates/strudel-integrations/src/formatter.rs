//! Adapter over `strudel-formatter` through a persistent Node bridge.

use std::{path::Path, process::Stdio, time::Duration};

use serde_json::{Value, json};
use strudel_core::{
    BoxFuture, Diagnostic, DiagnosticSource, FormatCheck, FormatOutcome, FormatRequest, Formatter,
    IntegrationError, Severity, SourceRange,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::Mutex,
    time::timeout,
};

use crate::offsets::utf16_to_location;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

struct Inner {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

impl Inner {
    async fn call(&mut self, request: Value) -> Result<Value, IntegrationError> {
        let mut line = serde_json::to_string(&request)
            .map_err(|error| IntegrationError::Internal(format!("bridge request: {error}")))?;
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|error| IntegrationError::BackendFailed {
                backend: "formatter".to_owned(),
                reason: format!("write: {error}"),
            })?;
        self.stdin
            .flush()
            .await
            .map_err(|error| IntegrationError::BackendFailed {
                backend: "formatter".to_owned(),
                reason: format!("flush: {error}"),
            })?;

        let mut response = String::new();
        timeout(REQUEST_TIMEOUT, self.stdout.read_line(&mut response))
            .await
            .map_err(|_| IntegrationError::BackendFailed {
                backend: "formatter".to_owned(),
                reason: "bridge timed out".to_owned(),
            })?
            .map_err(|error| IntegrationError::BackendFailed {
                backend: "formatter".to_owned(),
                reason: format!("read: {error}"),
            })?;
        if response.is_empty() {
            return Err(IntegrationError::BackendUnavailable {
                backend: "formatter".to_owned(),
                reason: "bridge exited".to_owned(),
            });
        }
        let value: Value = serde_json::from_str(response.trim()).map_err(|error| {
            IntegrationError::BackendFailed {
                backend: "formatter".to_owned(),
                reason: format!("invalid bridge JSON: {error}"),
            }
        })?;
        if let Some(error) = value.get("error") {
            return Err(map_bridge_error(error));
        }
        value.get("result").cloned().ok_or_else(|| {
            bridge_failed(format!(
                "bridge response missing 'result' or 'error': {}",
                truncate(&response)
            ))
        })
    }
}

/// Formatter backed by the pinned npm package and its bridge script.
pub struct FormatterAdapter {
    inner: Mutex<Inner>,
}

impl FormatterAdapter {
    /// Start a persistent Node bridge and verify it responds.
    pub async fn new(node_runtime: &str, bridge: &Path) -> Result<Self, IntegrationError> {
        let mut child = Command::new(node_runtime)
            .arg(bridge)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| {
                IntegrationError::unavailable("formatter", format!("cannot start node: {error}"))
            })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| IntegrationError::unavailable("formatter", "no stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| IntegrationError::unavailable("formatter", "no stdout"))?;
        let mut inner = Inner {
            child,
            stdin,
            stdout: BufReader::new(stdout),
        };
        inner.call(json!({"mode": "check", "source": ""})).await?;
        Ok(Self {
            inner: Mutex::new(inner),
        })
    }
}

impl Formatter for FormatterAdapter {
    fn format<'a>(
        &'a self,
        request: &'a FormatRequest,
    ) -> BoxFuture<'a, Result<FormatOutcome, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            let call = match request.range {
                Some(range) => json!({
                    "mode": "format_range",
                    "source": request.source,
                    "options": request.options,
                    "range": {
                        "startUtf16": range.start_utf16,
                        "endUtf16": range.end_utf16,
                    },
                }),
                None => json!({
                    "mode": "format",
                    "source": request.source,
                    "options": request.options,
                }),
            };
            let value = inner.call(call).await?;
            let formatted = value["formatted"].as_str().ok_or_else(|| {
                bridge_failed(format!(
                    "format result missing 'formatted': {}",
                    truncate(&value)
                ))
            })?;
            let changed = bool_field(&value, "changed", "format")?;
            let partial = value["metadata"]["partial"]
                .as_bool()
                .ok_or_else(|| bridge_failed("format result missing 'metadata.partial'"))?;
            Ok(FormatOutcome {
                formatted: formatted.to_owned(),
                changed,
                diagnostics: map_diagnostics(value.get("diagnostics"), &request.source),
                partial,
            })
        })
    }

    fn check<'a>(
        &'a self,
        request: &'a FormatRequest,
    ) -> BoxFuture<'a, Result<FormatCheck, IntegrationError>> {
        Box::pin(async move {
            let mut inner = self.inner.lock().await;
            let value = inner
                .call(json!({
                    "mode": "check",
                    "source": request.source,
                    "options": request.options,
                }))
                .await?;
            Ok(FormatCheck {
                changed: bool_field(&value, "changed", "check")?,
                diagnostics: map_diagnostics(value.get("diagnostics"), &request.source),
            })
        })
    }
}

/// Reported when the Node runtime or npm package is unavailable.
pub struct UnavailableFormatter {
    reason: String,
}

impl UnavailableFormatter {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl Formatter for UnavailableFormatter {
    fn format<'a>(
        &'a self,
        _request: &'a FormatRequest,
    ) -> BoxFuture<'a, Result<FormatOutcome, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }

    fn check<'a>(
        &'a self,
        _request: &'a FormatRequest,
    ) -> BoxFuture<'a, Result<FormatCheck, IntegrationError>> {
        Box::pin(async move { Err(unavailable(&self.reason)) })
    }
}

fn unavailable(reason: &str) -> IntegrationError {
    IntegrationError::unavailable("formatter", reason)
}

fn bridge_failed(reason: impl Into<String>) -> IntegrationError {
    IntegrationError::BackendFailed {
        backend: "formatter".to_owned(),
        reason: reason.into(),
    }
}

fn truncate(value: &impl std::fmt::Display) -> String {
    let text = value.to_string();
    if text.chars().count() <= 300 {
        return text;
    }
    let prefix: String = text.chars().take(300).collect();
    format!("{prefix}... ({} bytes total)", text.len())
}

fn bool_field(value: &Value, field: &str, mode: &str) -> Result<bool, IntegrationError> {
    value[field].as_bool().ok_or_else(|| {
        bridge_failed(format!(
            "{mode} result missing boolean '{field}': {}",
            truncate(value)
        ))
    })
}

fn map_bridge_error(error: &Value) -> IntegrationError {
    let code = error["code"].as_str().unwrap_or("formatter_error");
    let message = error["message"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("formatter bridge error: {}", truncate(error)));
    match code {
        "FormatterConfigError" | "invalid_json" => IntegrationError::invalid_input(message),
        "unsupported_mode" => IntegrationError::unsupported("formatter", message),
        _ => bridge_failed(message),
    }
}

fn map_diagnostics(value: Option<&Value>, source: &str) -> Vec<Diagnostic> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .map(|item| {
            let severity = match item["severity"].as_str() {
                Some("error") => Severity::Error,
                Some("warning") => Severity::Warning,
                Some("info") | Some("information") => Severity::Information,
                _ => Severity::Hint,
            };
            let range = match (item["startUtf16"].as_u64(), item["endUtf16"].as_u64()) {
                (Some(start), Some(end)) => Some(SourceRange {
                    start: utf16_to_location(source, start as usize),
                    end: utf16_to_location(source, end as usize),
                }),
                _ => None,
            };
            Diagnostic {
                severity,
                code: item["code"]
                    .as_str()
                    .unwrap_or("formatter_diagnostic")
                    .to_owned(),
                message: item["message"]
                    .as_str()
                    .unwrap_or("Formatter reported a diagnostic without a message")
                    .to_owned(),
                source: DiagnosticSource::Formatter,
                range,
            }
        })
        .collect()
}
