//! Deterministic tests for backend responses that must not be silently ignored.
//!
//! Fake Node scripts emulate a misbehaving formatter bridge or LSP server so
//! malformed payloads and backend failures surface as explicit errors.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::id,
};

use serde_json::json;
use strudel_core::{AnalysisRequest, FormatRequest, Formatter, IntegrationError, LanguageAnalyzer};
use strudel_integrations::{FormatterAdapter, LspAdapter};

fn fixture_dir(name: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("strudel-mcp-{name}-{}-{nonce}", id()));
    fs::create_dir_all(&dir).expect("create fixture dir");
    dir
}

fn write_file(dir: &Path, name: &str, contents: &str) -> PathBuf {
    let path = dir.join(name);
    let source = if name.ends_with(".js") {
        format!("#!/usr/bin/env node\n{contents}")
    } else {
        contents.to_owned()
    };
    fs::write(&path, source).expect("write fixture");
    if name.ends_with(".js") {
        let mut permissions = fs::metadata(&path).expect("metadata").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).expect("make script executable");
    }
    path
}

fn format_request() -> FormatRequest {
    FormatRequest {
        source: "$ : note(\"c3\")".to_owned(),
        options: json!({}),
        range: None,
    }
}

fn analysis_request() -> AnalysisRequest {
    AnalysisRequest {
        uri: "file:///errors.strdl".to_owned(),
        source: "note(\"c3\")".to_owned(),
        version: 1,
        position: None,
    }
}

#[tokio::test]
async fn formatter_bridge_missing_result_is_an_error() {
    let dir = fixture_dir("formatter-missing-result");
    let bridge = write_file(
        &dir,
        "bridge.js",
        r#"
let calls = 0;
process.stdin.on('data', () => {
  calls += 1;
  const response = calls === 1
    ? { result: { formatted: '', changed: false, diagnostics: [], metadata: { partial: false } } }
    : { unexpected: true };
  process.stdout.write(JSON.stringify(response) + '\n');
});
"#,
    );
    let adapter = FormatterAdapter::new("node", &bridge)
        .await
        .expect("bridge starts");
    let error = adapter
        .format(&format_request())
        .await
        .expect_err("missing result is reported");
    assert!(
        matches!(error, IntegrationError::BackendFailed { .. }),
        "{error:?}"
    );
    assert!(
        error.to_string().contains("missing 'result' or 'error'"),
        "{error}"
    );
}

#[tokio::test]
async fn formatter_bridge_missing_fields_are_an_error() {
    let dir = fixture_dir("formatter-missing-fields");
    let bridge = write_file(
        &dir,
        "bridge.js",
        r#"
let calls = 0;
process.stdin.on('data', () => {
  calls += 1;
  const response = calls === 1
    ? { result: { formatted: '', changed: false, diagnostics: [], metadata: { partial: false } } }
    : { result: { formatted: '$: note("c3")' } };
  process.stdout.write(JSON.stringify(response) + '\n');
});
"#,
    );
    let adapter = FormatterAdapter::new("node", &bridge)
        .await
        .expect("bridge starts");
    let error = adapter
        .format(&format_request())
        .await
        .expect_err("missing 'changed' is reported");
    assert!(
        error.to_string().contains("missing boolean 'changed'"),
        "{error}"
    );
}

const FAKE_LSP_SERVER: &str = r#"
const fs = require('fs');
const path = require('path');
const capabilities = JSON.parse(fs.readFileSync(path.join(__dirname, 'capabilities.json'), 'utf8'));
let buffer = Buffer.alloc(0);
function send(message) {
  const body = Buffer.from(JSON.stringify(message), 'utf8');
  process.stdout.write(`Content-Length: ${body.length}\r\n\r\n`);
  process.stdout.write(body);
}
function readMessage() {
  const headerEnd = buffer.indexOf('\r\n\r\n');
  if (headerEnd === -1) return null;
  const header = buffer.subarray(0, headerEnd).toString('utf8');
  const match = /Content-Length: (\d+)/i.exec(header);
  const length = Number(match[1]);
  const start = headerEnd + 4;
  if (buffer.length < start + length) return null;
  const body = buffer.subarray(start, start + length).toString('utf8');
  buffer = buffer.subarray(start + length);
  return JSON.parse(body);
}
process.stdin.on('data', (chunk) => {
  buffer = Buffer.concat([buffer, chunk]);
  for (let message = readMessage(); message; message = readMessage()) {
    if (message.method === 'initialize') {
      send({ jsonrpc: '2.0', id: message.id, result: { capabilities } });
    } else if (message.method === 'initialized' || message.method === 'textDocument/didOpen' || message.method === 'textDocument/didClose') {
      continue;
    } else if (message.method === 'textDocument/hover') {
      send({ jsonrpc: '2.0', id: message.id, error: { code: -32000, message: 'hover exploded' } });
    } else if (message.method === 'textDocument/diagnostic') {
      send({ jsonrpc: '2.0', id: message.id, result: { kind: 'full' } });
    } else if (message.method === 'textDocument/completion'
      || message.method === 'textDocument/documentSymbol'
      || message.method === 'textDocument/codeAction') {
      send({ jsonrpc: '2.0', id: message.id, result: { unexpected: true } });
    } else {
      send({ jsonrpc: '2.0', id: message.id, result: null });
    }
  }
});
"#;

/// Spawn a freshly written fixture script, retrying transient ETXTBSY from
/// the kernel/overlayfs while the executable is still settling.
async fn start_fake_lsp(command: &str) -> Result<LspAdapter, strudel_core::IntegrationError> {
    for _ in 0..5 {
        match LspAdapter::new(command).await {
            Ok(adapter) => return Ok(adapter),
            Err(error) if error.to_string().contains("Text file busy") => {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
            Err(error) => return Err(error),
        }
    }
    LspAdapter::new(command).await
}

fn fake_lsp(name: &str, capabilities: &str) -> String {
    let dir = fixture_dir(&format!("lsp-{name}"));
    write_file(&dir, "capabilities.json", capabilities);
    write_file(&dir, "server.js", FAKE_LSP_SERVER)
        .to_string_lossy()
        .into_owned()
}

#[tokio::test]
async fn lsp_hover_errors_are_not_silently_dropped() {
    let command = fake_lsp("hover", r#"{"hoverProvider":true}"#);
    let adapter = start_fake_lsp(&command).await.expect("LSP server starts");
    let error = adapter
        .explain(&analysis_request())
        .await
        .expect_err("hover error is reported");
    assert!(
        matches!(error, IntegrationError::BackendFailed { .. }),
        "{error:?}"
    );
    let text = error.to_string();
    assert!(text.contains("textDocument/hover"), "{text}");
    assert!(text.contains("hover exploded"), "{text}");
}

#[tokio::test]
async fn lsp_pull_diagnostics_without_items_is_an_error() {
    let command = fake_lsp("pull", r#"{"diagnosticProvider":{}}"#);
    let adapter = start_fake_lsp(&command).await.expect("LSP server starts");
    let error = adapter
        .diagnostics(&analysis_request())
        .await
        .expect_err("missing items is reported");
    assert!(
        error.to_string().contains("missing 'items' array"),
        "{error}"
    );
}

#[tokio::test]
async fn lsp_malformed_tier2_responses_are_errors() {
    let command = fake_lsp(
        "tier2",
        r#"{"completionProvider":{},"documentSymbolProvider":true,"codeActionProvider":true}"#,
    );
    let adapter = start_fake_lsp(&command).await.expect("LSP server starts");
    let request = analysis_request();

    let error = adapter
        .complete(&request)
        .await
        .expect_err("malformed completion is reported");
    assert!(
        error.to_string().contains("missing 'items' array"),
        "{error}"
    );

    let error = adapter
        .document_symbols(&request)
        .await
        .expect_err("malformed symbols are reported");
    assert!(
        error.to_string().contains("missing symbol array"),
        "{error}"
    );

    let error = adapter
        .code_actions(&request)
        .await
        .expect_err("malformed code actions are reported");
    assert!(
        error.to_string().contains("missing action array"),
        "{error}"
    );
}

#[tokio::test]
async fn lsp_initialize_without_capabilities_is_an_error() {
    let dir = fixture_dir("lsp-init-malformed");
    let command = write_file(
        &dir,
        "server.js",
        r#"
let buffer = Buffer.alloc(0);
process.stdin.on('data', (chunk) => {
  buffer = Buffer.concat([buffer, chunk]);
  const end = buffer.indexOf('\r\n\r\n');
  if (end === -1) return;
  const length = Number(/Content-Length: (\d+)/i.exec(buffer.subarray(0, end).toString('utf8'))[1]);
  const start = end + 4;
  if (buffer.length < start + length) return;
  const message = JSON.parse(buffer.subarray(start, start + length).toString('utf8'));
  const body = Buffer.from(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: {} }), 'utf8');
  process.stdout.write(`Content-Length: ${body.length}\r\n\r\n`);
  process.stdout.write(body);
});
"#,
    );
    let error = start_fake_lsp(&command.to_string_lossy())
        .await
        .err()
        .expect("missing capabilities is reported");
    assert!(
        error.to_string().contains("missing 'capabilities'"),
        "{error}"
    );
}
