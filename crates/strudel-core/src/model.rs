use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::IntegrationError;

const fn default_limit() -> u32 {
    10
}

const fn default_max_nodes() -> u32 {
    1000
}

/// UTF-16 line/column location, matching LSP and formatter conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceLocation {
    pub line: u32,
    pub utf16_column: u32,
}

/// A UTF-16 based range. Never mix this with [`ByteSpan`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceRange {
    pub start: SourceLocation,
    pub end: SourceLocation,
}

/// Byte-based point reported by tree-sitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BytePoint {
    pub row: u32,
    pub byte_column: u32,
}

/// Byte-based span reported by tree-sitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ByteSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_point: BytePoint,
    pub end_point: BytePoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Information,
    Hint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSource {
    Syntax,
    Strudel,
    StrudelMini,
    Formatter,
    Backend,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub source: DiagnosticSource,
    pub range: Option<SourceRange>,
}

/// MCP-independent structured syntax tree.
///
/// Each child node is stored exactly once in `children`. `fields` maps a field
/// name to indices into that vector; duplicating subtrees here grows output
/// exponentially with nesting depth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StructuredNode {
    pub kind: String,
    pub named: bool,
    pub span: Option<ByteSpan>,
    pub text: Option<String>,
    pub fields: BTreeMap<String, Vec<usize>>,
    pub children: Vec<StructuredNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CoverageInfo {
    pub grammar: String,
    pub grammar_version: String,
    pub parser_version: String,
    pub has_errors: bool,
    pub unsupported_constructs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Function,
    Method,
    MiniNotationOperator,
    MiniNotationConstruct,
    Package,
    Audio,
    MusicTheory,
    Concept,
    Example,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verification {
    Verified,
    SourceVerified,
    DocumentationDerived,
    PartiallyVerified,
    Unverified,
    Deprecated,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchKind {
    ExactId,
    ExactName,
    ExactAlias,
    Symbol,
    Prefix,
    Fuzzy,
    Category,
    Package,
    Description,
    Example,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DocQuery {
    /// Name, alias, symbol, or keyword to find.
    #[schemars(length(min = 1, max = 200))]
    pub query: String,
    /// Maximum number of results to return.
    #[serde(default = "default_limit")]
    #[schemars(range(min = 1, max = 50))]
    pub limit: u32,
    pub entity_type: Option<EntityKind>,
    pub category: Option<String>,
    pub package: Option<String>,
    pub tag: Option<String>,
}

impl DocQuery {
    /// Check the query against domain and configured limits.
    pub fn validate(&self, max_limit: u32) -> Result<(), IntegrationError> {
        if self.query.is_empty() {
            return Err(IntegrationError::invalid_input("query must not be empty"));
        }
        if self.query.len() > 200 {
            return Err(IntegrationError::invalid_input(
                "query must be at most 200 bytes",
            ));
        }
        if !(1..=max_limit).contains(&self.limit) {
            return Err(IntegrationError::invalid_input(format!(
                "limit must be between 1 and {max_limit}"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DocHit {
    pub id: String,
    pub name: String,
    pub entity_type: EntityKind,
    pub summary: Option<String>,
    pub score: i32,
    pub match_kind: MatchKind,
    pub package: Option<String>,
    pub verification: Verification,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DocEntry {
    pub id: String,
    pub name: String,
    pub entity_type: EntityKind,
    pub description: Option<String>,
    pub aliases: Vec<String>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub package: Option<String>,
    pub verification: Verification,
    pub version: Option<String>,
    pub sources: Vec<String>,
    pub relationships: Vec<String>,
    /// Domain-specific fields stay as JSON at the boundary.
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExampleRef {
    pub id: String,
    pub name: Option<String>,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ParseRequest {
    /// Strudel source text to inspect.
    #[schemars(length(min = 1, max = 65536))]
    pub source: String,
    #[serde(default = "default_include_text")]
    pub include_text: bool,
    #[serde(default = "default_max_nodes")]
    #[schemars(range(min = 1, max = 20000))]
    pub max_nodes: u32,
}

const fn default_include_text() -> bool {
    true
}

impl ParseRequest {
    /// Check the source against configured size and node limits.
    pub fn validate(&self, max_bytes: usize, max_nodes: u32) -> Result<(), IntegrationError> {
        if self.source.is_empty() {
            return Err(IntegrationError::invalid_input("source must not be empty"));
        }
        if self.source.len() > max_bytes {
            return Err(IntegrationError::invalid_input(format!(
                "source must be at most {max_bytes} bytes"
            )));
        }
        if !(1..=max_nodes).contains(&self.max_nodes) {
            return Err(IntegrationError::invalid_input(format!(
                "max_nodes must be between 1 and {max_nodes}"
            )));
        }
        Ok(())
    }
}

/// Request for syntax-only mini-notation structure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MiniRequest {
    /// Mini-notation pattern text (not JavaScript source).
    #[schemars(length(min = 1, max = 65536))]
    pub source: String,
    #[serde(default = "default_include_text")]
    pub include_text: bool,
    #[serde(default = "default_max_nodes")]
    #[schemars(range(min = 1, max = 20000))]
    pub max_nodes: u32,
    /// Include provenance-tagged Atlas operator cross-references.
    #[serde(default)]
    pub include_docs: bool,
}

impl MiniRequest {
    /// Check the mini-notation source against configured size and node limits.
    pub fn validate(&self, max_bytes: usize, max_nodes: u32) -> Result<(), IntegrationError> {
        if self.source.is_empty() {
            return Err(IntegrationError::invalid_input("source must not be empty"));
        }
        if self.source.len() > max_bytes {
            return Err(IntegrationError::invalid_input(format!(
                "source must be at most {max_bytes} bytes"
            )));
        }
        if !(1..=max_nodes).contains(&self.max_nodes) {
            return Err(IntegrationError::invalid_input(format!(
                "max_nodes must be between 1 and {max_nodes}"
            )));
        }
        Ok(())
    }
}

/// Syntax-only mini-notation CST outcome; no timing, pitch or evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MiniOutcome {
    pub source: String,
    pub patterns: Vec<StructuredNode>,
    pub diagnostics: Vec<Diagnostic>,
    pub truncated: bool,
    pub syntax_only: bool,
    pub grammar_version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ParseOutcome {
    pub root: StructuredNode,
    pub diagnostics: Vec<Diagnostic>,
    /// Structural CST views of recognized mini-notation patterns.
    pub mini_notation: Vec<StructuredNode>,
    pub coverage: CoverageInfo,
    pub truncated: bool,
}

/// Request for one canonical documentation entity by ID or alias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MetadataRequest {
    /// Canonical Atlas entity ID or alias.
    #[schemars(length(min = 1, max = 200))]
    pub id: String,
}

impl MetadataRequest {
    /// Check the identifier before invoking the documentation backend.
    pub fn validate(&self) -> Result<(), IntegrationError> {
        if self.id.trim().is_empty() {
            return Err(IntegrationError::invalid_input("id must not be empty"));
        }
        if self.id.len() > 200 {
            return Err(IntegrationError::invalid_input(
                "id must be at most 200 bytes",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisRequest {
    pub uri: String,
    pub source: String,
    pub version: i64,
    /// UTF-16 position for hover/signature requests; defaults to 0:0.
    #[serde(default)]
    pub position: Option<SourceLocation>,
}

/// Bounded editor cursor or range location (UTF-16, LSP-style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ContextLocation {
    pub line: u32,
    pub utf16_column: u32,
}

/// One bounded editor diagnostic copied into a context snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextDiagnostic {
    pub severity: String,
    pub code: String,
    pub message: String,
}

/// Allow-listed, bounded live editor context snapshot.
///
/// `deny_unknown_fields` prevents callers from slipping secrets or arbitrary
/// buffer content into a session context file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SessionContext {
    pub uri: String,
    pub version: i64,
    pub language_id: String,
    pub cursor: ContextLocation,
    #[serde(default)]
    pub selection: Option<SourceRange>,
    /// Bounded excerpt chosen by the editor, typically the active line or selection.
    pub pattern_excerpt: String,
    #[serde(default)]
    pub diagnostics: Vec<ContextDiagnostic>,
    /// Unix epoch milliseconds when the snapshot was captured.
    pub captured_at_ms: u64,
}

impl SessionContext {
    /// Validate the snapshot against privacy and size bounds.
    pub fn validate(
        &self,
        max_excerpt_bytes: usize,
        max_diagnostics: usize,
    ) -> Result<(), IntegrationError> {
        if self.uri.trim().is_empty() || !self.uri.contains("://") {
            return Err(IntegrationError::invalid_input(
                "context uri must be an absolute URI",
            ));
        }
        if self.version < 0 {
            return Err(IntegrationError::invalid_input(
                "context version must be non-negative",
            ));
        }
        if self.language_id.trim().is_empty() {
            return Err(IntegrationError::invalid_input(
                "context language_id must not be empty",
            ));
        }
        if self.pattern_excerpt.len() > max_excerpt_bytes {
            return Err(IntegrationError::invalid_input(format!(
                "context pattern_excerpt exceeds {max_excerpt_bytes} bytes"
            )));
        }
        if self.diagnostics.len() > max_diagnostics {
            return Err(IntegrationError::invalid_input(format!(
                "context diagnostics exceed {max_diagnostics} items"
            )));
        }
        Ok(())
    }
}

/// One bounded LSP completion candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CompletionItem {
    pub label: String,
    pub kind: Option<String>,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub deprecated: bool,
    pub replacement: Option<SourceRange>,
}

/// Bounded completion result; never executes or inserts code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CompletionOutcome {
    pub items: Vec<CompletionItem>,
    pub truncated: bool,
    pub is_incomplete: bool,
}

/// One document symbol entry, flattened with its nesting depth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SymbolInfo {
    pub name: String,
    pub kind: String,
    pub depth: u32,
    pub range: Option<SourceRange>,
    pub selection_range: Option<SourceRange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SymbolOutcome {
    pub symbols: Vec<SymbolInfo>,
    pub truncated: bool,
}

/// One LSP code action summary; edits are counted, never applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CodeActionInfo {
    pub title: String,
    pub kind: Option<String>,
    pub diagnostics: Vec<String>,
    pub edit_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CodeActionOutcome {
    pub actions: Vec<CodeActionInfo>,
    pub truncated: bool,
}

/// One bounded event from a muted Strudel runtime evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PatternEvent {
    pub onset: f64,
    pub cycle: u32,
    pub value: String,
    pub kind: String,
    pub duration: f64,
}

/// Request for opt-in muted runtime evaluation of Strudel source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PatternRunRequest {
    /// Strudel source to evaluate without audible output.
    #[schemars(length(min = 1, max = 65536))]
    pub source: String,
    #[serde(default = "default_max_events")]
    #[schemars(range(min = 1, max = 200))]
    pub max_events: u32,
    #[serde(default = "default_max_ms")]
    #[schemars(range(min = 1, max = 5000))]
    pub max_ms: u32,
}

const fn default_max_events() -> u32 {
    200
}

const fn default_max_ms() -> u32 {
    2000
}

impl PatternRunRequest {
    /// Validate the request against domain and runtime bounds.
    pub fn validate(&self, max_bytes: usize) -> Result<(), IntegrationError> {
        if self.source.is_empty() {
            return Err(IntegrationError::invalid_input("source must not be empty"));
        }
        if self.source.len() > max_bytes {
            return Err(IntegrationError::invalid_input(format!(
                "source must be at most {max_bytes} bytes"
            )));
        }
        if !(1..=200).contains(&self.max_events) {
            return Err(IntegrationError::invalid_input(
                "max_events must be between 1 and 200",
            ));
        }
        if !(1..=5000).contains(&self.max_ms) {
            return Err(IntegrationError::invalid_input(
                "max_ms must be between 1 and 5000",
            ));
        }
        Ok(())
    }
}

/// Bounded, muted runtime evaluation outcome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PatternEvents {
    pub evaluated: bool,
    pub audible: bool,
    pub runtime_version: String,
    pub events: Vec<PatternEvent>,
    pub cycle_duration: Option<f64>,
    pub truncated: bool,
    pub network_samples_blocked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Explanation {
    pub title: String,
    pub detail: String,
    pub range: Option<SourceRange>,
    pub doc_ids: Vec<String>,
}

/// UTF-16 code-unit range used by the formatter's safe range mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FormatRange {
    #[schemars(range(min = 0))]
    pub start_utf16: u32,
    #[schemars(range(min = 0))]
    pub end_utf16: u32,
}

impl FormatRange {
    /// Check that the range is ordered.
    pub fn validate(&self, source_len_utf16: usize) -> Result<(), IntegrationError> {
        if self.start_utf16 > self.end_utf16 {
            return Err(IntegrationError::invalid_input(
                "range.start_utf16 must not exceed range.end_utf16",
            ));
        }
        if (self.end_utf16 as usize) > source_len_utf16 {
            return Err(IntegrationError::invalid_input(format!(
                "range.end_utf16 {} exceeds source length {source_len_utf16}",
                self.end_utf16
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FormatRequest {
    pub source: String,
    /// Formatter options, passed through without reinterpretation.
    pub options: serde_json::Value,
    /// Optional UTF-16 range for safe range formatting.
    #[serde(default)]
    pub range: Option<FormatRange>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FormatOutcome {
    pub formatted: String,
    pub changed: bool,
    pub diagnostics: Vec<Diagnostic>,
    pub partial: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FormatCheck {
    pub changed: bool,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResourceDescriptor {
    pub uri: String,
    pub name: String,
    pub description: Option<String>,
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResourceBody {
    pub uri: String,
    pub mime_type: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MiniAnalysisRequest {
    pub source: String,
    pub owner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MiniAnalysis {
    pub nodes: Vec<StructuredNode>,
    pub diagnostics: Vec<Diagnostic>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_query_defaults_are_applied() {
        let query: DocQuery =
            serde_json::from_value(serde_json::json!({"query": "gain"})).expect("deserialize");
        assert_eq!(query.limit, 10);
        assert!(query.entity_type.is_none());
        assert_eq!(query.validate(50), Ok(()));
    }

    #[test]
    fn doc_query_validation_rejects_bad_inputs() {
        let mut query: DocQuery =
            serde_json::from_value(serde_json::json!({"query": "gain"})).expect("deserialize");
        query.query.clear();
        assert!(query.validate(50).is_err());

        let query: DocQuery = serde_json::from_value(serde_json::json!({
            "query": "gain",
            "limit": 51
        }))
        .expect("deserialize");
        assert!(query.validate(50).is_err());
    }

    #[test]
    fn parse_request_defaults_and_validation() {
        let request: ParseRequest = serde_json::from_value(serde_json::json!({
            "source": "note(\"c3\")"
        }))
        .expect("deserialize");
        assert!(request.include_text);
        assert_eq!(request.max_nodes, 1000);
        assert_eq!(request.validate(65536, 20000), Ok(()));

        let empty = ParseRequest {
            source: String::new(),
            include_text: true,
            max_nodes: 5000,
        };
        assert!(empty.validate(65536, 20000).is_err());
    }

    #[test]
    fn diagnostic_round_trips_through_json() {
        let diagnostic = Diagnostic {
            severity: Severity::Warning,
            code: "syntax-error".to_owned(),
            message: "unexpected token".to_owned(),
            source: DiagnosticSource::Syntax,
            range: Some(SourceRange {
                start: SourceLocation {
                    line: 0,
                    utf16_column: 3,
                },
                end: SourceLocation {
                    line: 0,
                    utf16_column: 4,
                },
            }),
        };
        let json = serde_json::to_string(&diagnostic).expect("serialize");
        let decoded: Diagnostic = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, diagnostic);
        assert!(json.contains("\"syntax-error\""));
        assert!(json.contains("\"warning\""));
    }

    #[test]
    fn structured_node_round_trips_through_json() {
        let node = StructuredNode {
            kind: "source_file".to_owned(),
            named: true,
            span: None,
            text: None,
            fields: BTreeMap::new(),
            children: vec![StructuredNode {
                kind: "expression_statement".to_owned(),
                named: true,
                span: None,
                text: Some("note(\"c3\")".to_owned()),
                fields: BTreeMap::new(),
                children: Vec::new(),
            }],
        };
        let json = serde_json::to_string(&node).expect("serialize");
        let decoded: StructuredNode = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, node);
    }
}
