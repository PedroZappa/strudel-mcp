//! Real integration tests against the pinned npm backends.
//!
//! These tests use the actual `strudel-lsp-server` and `strudel-formatter`
//! binaries installed by `npm install`. They are distinct from mocked adapter
//! tests and fail loudly when the npm install is absent so CI never passes
//! with zero real-backend coverage.

use std::path::Path;

use serde_json::json;
use strudel_core::{
    AnalysisRequest, FormatRange, FormatRequest, Formatter, LanguageAnalyzer, SourceLocation,
};
use strudel_integrations::{FormatterAdapter, LspAdapter};

const LSP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../node_modules/.bin/strudel-lsp-server"
);
const BRIDGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/resources/formatter_bridge.js");

fn request(source: &str) -> AnalysisRequest {
    AnalysisRequest {
        uri: "file:///phase3.strdl".to_owned(),
        source: source.to_owned(),
        version: 1,
        position: None,
    }
}

#[tokio::test]
async fn real_lsp_returns_diagnostics_for_invalid_source() {
    if !Path::new(LSP).exists() {
        panic!("npm backend not installed; run `npm ci` before cargo test");
    }
    let adapter = LspAdapter::new(LSP).await.expect("start LSP server");
    let diagnostics = adapter
        .diagnostics(&request("notARealFunction(\"x\")"))
        .await
        .expect("diagnostics succeed");
    assert!(
        !diagnostics.is_empty(),
        "expected an unknown-global diagnostic from the real server"
    );
    assert!(diagnostics.iter().any(|item| item.code == "unknown-global"));
}

/// Regression: repeated diagnostics calls on one URI must reflect the current
/// source, not a `publishDiagnostics` notification left over from `didClose`.
#[tokio::test]
async fn real_lsp_diagnostics_do_not_reuse_stale_notifications() {
    if !Path::new(LSP).exists() {
        panic!("npm backend not installed; run `npm ci` before cargo test");
    }
    let adapter = LspAdapter::new(LSP).await.expect("start LSP server");
    let first = adapter
        .diagnostics(&request("notARealFunction(\"x\")"))
        .await
        .expect("first diagnostics succeed");
    assert!(first.iter().any(|item| item.code == "unknown-global"));

    let second = adapter
        .diagnostics(&request("otherMissingSymbol()"))
        .await
        .expect("second diagnostics succeed");
    assert!(
        second
            .iter()
            .any(|item| item.message.contains("otherMissingSymbol")),
        "expected diagnostics for the second source, got: {second:?}"
    );
    assert!(
        !second
            .iter()
            .any(|item| item.message.contains("notARealFunction")),
        "stale diagnostics from the first source leaked into the second call: {second:?}"
    );
}

#[tokio::test]
async fn real_lsp_explains_a_valid_expression() {
    if !Path::new(LSP).exists() {
        panic!("npm backend not installed; run `npm ci` before cargo test");
    }
    let adapter = LspAdapter::new(LSP).await.expect("start LSP server");
    let explanations = adapter
        .explain(&request("note(\"c3 e3 g3\").gain(0.7)"))
        .await
        .expect("explain succeeds");
    assert!(
        !explanations.is_empty(),
        "expected hover or signature help from the real server"
    );
}

#[tokio::test]
async fn real_lsp_completes_a_pattern_method() {
    if !Path::new(LSP).exists() {
        panic!("npm backend not installed; run `npm ci` before cargo test");
    }
    let adapter = LspAdapter::new(LSP).await.expect("start LSP server");
    let mut request = request("note(\"c3\").g");
    request.position = Some(SourceLocation {
        line: 0,
        utf16_column: 13,
    });
    let outcome = adapter
        .complete(&request)
        .await
        .expect("completion succeeds");
    assert!(
        outcome.items.iter().any(|item| item.label == "gain"),
        "expected gain in completions: {:?}",
        outcome.items
    );
}

#[tokio::test]
async fn real_lsp_returns_document_symbols() {
    if !Path::new(LSP).exists() {
        panic!("npm backend not installed; run `npm ci` before cargo test");
    }
    let adapter = LspAdapter::new(LSP).await.expect("start LSP server");
    let outcome = adapter
        .document_symbols(&request("const kick = \"bd sd\";\ns(kick);"))
        .await
        .expect("symbols succeed");
    assert!(
        outcome.symbols.iter().any(|symbol| symbol.name == "kick"),
        "expected kick symbol: {:?}",
        outcome.symbols
    );
}

#[tokio::test]
async fn real_lsp_returns_code_action_summaries() {
    if !Path::new(LSP).exists() {
        panic!("npm backend not installed; run `npm ci` before cargo test");
    }
    let adapter = LspAdapter::new(LSP).await.expect("start LSP server");
    let mut request = request("const kick = \"bd sd\";\ns(kick);");
    request.position = Some(SourceLocation {
        line: 0,
        utf16_column: 6,
    });
    let outcome = adapter
        .code_actions(&request)
        .await
        .expect("code actions succeed");
    assert!(
        outcome
            .actions
            .iter()
            .any(|action| action.title.contains("kick")),
        "expected an inline constant action: {:?}",
        outcome.actions
    );
}

#[tokio::test]
async fn real_formatter_formats_source() {
    if !Path::new(BRIDGE).exists() {
        panic!("formatter bridge missing; run `npm ci` before cargo test");
    }
    let adapter = FormatterAdapter::new("node", Path::new(BRIDGE))
        .await
        .expect("start formatter bridge");
    let outcome = adapter
        .format(&FormatRequest {
            source: "$ : note(\"c3\")".to_owned(),
            options: json!({}),
            range: None,
        })
        .await
        .expect("format succeeds");
    assert!(outcome.changed);
    assert_eq!(outcome.formatted, "$: note(\"c3\")");
    assert!(!outcome.partial);
}

#[tokio::test]
async fn real_formatter_formats_a_utf16_range() {
    if !Path::new(BRIDGE).exists() {
        panic!("formatter bridge missing; run `npm ci` before cargo test");
    }
    let adapter = FormatterAdapter::new("node", Path::new(BRIDGE))
        .await
        .expect("start formatter bridge");
    let outcome = adapter
        .format(&FormatRequest {
            source: "$ : note(\"c3\")".to_owned(),
            options: json!({}),
            range: Some(FormatRange {
                start_utf16: 0,
                end_utf16: 3,
            }),
        })
        .await
        .expect("range format succeeds");
    assert!(outcome.changed);
    assert_eq!(outcome.formatted, "$: note(\"c3\")");
    assert!(!outcome.partial);
}
