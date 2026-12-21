# Shared intelligence interfaces (proposed contracts)

Status: design proposal for Phase 1. No implementation exists yet. Types live
in `strudel-core`; adapters in `strudel-integrations` implement the traits.
`rmcp` types must not appear in this layer.

## Domain value types

```rust
/// UTF-16 line/column location, matching LSP and formatter conventions.
pub struct SourceLocation { pub line: u32, pub utf16_column: u32 }
pub struct SourceRange { pub start: SourceLocation, pub end: SourceLocation }

/// Byte offsets and byte-based points, matching tree-sitter.
pub struct BytePoint { pub row: u32, pub byte_column: u32 }
pub struct ByteSpan {
    pub start_byte: usize, pub end_byte: usize,
    pub start_point: BytePoint, pub end_point: BytePoint,
}

pub enum Severity { Error, Warning, Information, Hint }
pub enum DiagnosticSource { Syntax, Strudel, StrudelMini, Formatter, Backend }

pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub source: DiagnosticSource,
    pub range: Option<SourceRange>,
}

/// MCP-independent structured syntax tree.
/// Each child appears once in `children`; `fields` holds indices into it.
pub struct StructuredNode {
    pub kind: String,
    pub named: bool,
    pub span: Option<ByteSpan>,
    pub text: Option<String>,
    pub fields: BTreeMap<String, Vec<usize>>,
    pub children: Vec<StructuredNode>,
}

pub struct CoverageInfo {
    pub grammar: String,
    pub grammar_version: String,
    pub parser_version: String,
    pub has_errors: bool,
    pub unsupported_constructs: Vec<String>,
}
```

Offset-unit conversions are adapter responsibilities: tree-sitter produces
bytes, LSP and formatter produce UTF-16. A `SourceRange` is always UTF-16;
a `ByteSpan` is always bytes. Never mix them silently.

## Documentation types

```rust
pub enum EntityKind { Function, Method, MiniNotationOperator, MiniNotationConstruct,
                      Package, Audio, MusicTheory, Concept, Example, Other }
pub enum Verification { Verified, SourceVerified, DocumentationDerived,
                        PartiallyVerified, Unverified, Deprecated, Unknown }

pub enum MatchKind { ExactId, ExactName, ExactAlias, Symbol, Prefix, Fuzzy,
                     Category, Package, Description, Example, Other }

pub struct DocQuery {
    pub query: String,
    pub limit: u32,
    pub entity_type: Option<EntityKind>,
    pub category: Option<String>,
    pub package: Option<String>,
    pub tag: Option<String>,
}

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
    /// Domain-specific fields (parameters, examples, operator rules) stay as
    /// JSON at the boundary; no third knowledge model is created here.
    pub details: serde_json::Value,
}

pub struct ExampleRef { pub id: String, pub name: Option<String>, pub code: String }
```

These map from Atlas's `SearchResult`, `Entity`, `EntityType`, and
`VerificationStatus`. Atlas's types remain inside the adapter.

## Error taxonomy

```rust
pub enum IntegrationError {
    /// Malformed tool input, before any backend call.
    InvalidInput(String),
    /// User-correctable Strudel syntax problem; carries diagnostics.
    InvalidSyntax(Vec<Diagnostic>),
    /// Capability not implemented by this build.
    Unsupported { capability: String, reason: String },
    /// Required backend (Node, LSP, data file) is missing.
    BackendUnavailable { backend: String, reason: String },
    /// Backend started but failed or timed out.
    BackendFailed { backend: String, reason: String },
    /// Internal defect; never used to hide a known domain error.
    Internal(String),
}
```

Mapping to MCP, in `strudel-mcp`:

| Domain error | MCP response |
|---|---|
| `InvalidInput` for malformed tool arguments | `Err(McpError::invalid_params(..))` — protocol error |
| `InvalidSyntax` | `Ok(CallToolResult::error(..))` with structured diagnostics — user sees it |
| `Unsupported` | tool-level error carrying `capability` and `reason` |
| `BackendUnavailable` / `BackendFailed` | tool-level error with backend name; log detail to stderr |
| `Internal` | `Err(McpError::internal_error(..))` and structured log |

Empty lookup results are a successful response with an empty array, not an
error. A failed lookup is never returned as a successful empty result.

## Integration traits

Traits use a `BoxFuture<'a, T>` alias rather than native `async fn` in traits.
Native RPITIT is not object-safe, so the alias keeps `Arc<dyn Trait>` injection
possible without an extra proc-macro dependency. Implementations must be
`Send + Sync + 'static`.

```rust
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait DocumentationSource: Send + Sync {
    fn search<'a>(&'a self, query: &'a DocQuery)
        -> BoxFuture<'a, Result<Vec<DocHit>, IntegrationError>>;
    fn get<'a>(&'a self, id: &'a str)
        -> BoxFuture<'a, Result<Option<DocEntry>, IntegrationError>>;
    fn find_examples<'a>(&'a self, query: &'a DocQuery)
        -> BoxFuture<'a, Result<Vec<ExampleRef>, IntegrationError>>;
}

pub trait SyntaxParser: Send + Sync {
    fn parse<'a>(&'a self, request: &'a ParseRequest)
        -> BoxFuture<'a, Result<ParseOutcome, IntegrationError>>;
}

pub trait LanguageAnalyzer: Send + Sync {
    fn diagnostics<'a>(&'a self, request: &'a AnalysisRequest)
        -> BoxFuture<'a, Result<Vec<Diagnostic>, IntegrationError>>;
    fn explain<'a>(&'a self, request: &'a AnalysisRequest)
        -> BoxFuture<'a, Result<Vec<Explanation>, IntegrationError>>;
}

pub trait Formatter: Send + Sync {
    fn format<'a>(&'a self, request: &'a FormatRequest)
        -> BoxFuture<'a, Result<FormatOutcome, IntegrationError>>;
    fn check<'a>(&'a self, request: &'a FormatRequest)
        -> BoxFuture<'a, Result<FormatCheck, IntegrationError>>;
}

pub trait ResourceProvider: Send + Sync {
    fn list(&self) -> BoxFuture<'_, Vec<ResourceDescriptor>>;
    fn read<'a>(&'a self, uri: &'a str)
        -> BoxFuture<'a, Result<Option<ResourceBody>, IntegrationError>>;
}

/// Reserved contract. No implementation in milestone 2: upstream has no
/// headless mini-notation AST command, and a competing parser is forbidden.
pub trait MiniNotationParser: Send + Sync {
    fn analyze<'a>(&'a self, request: &'a MiniAnalysisRequest)
        -> BoxFuture<'a, Result<MiniAnalysis, IntegrationError>>;
}
```

Supporting request/response types:

```rust
pub struct ParseRequest {
    pub source: String,
    pub max_nodes: u32,         // resource limit
    pub include_text: bool,
}
pub struct ParseOutcome {
    pub root: StructuredNode,
    pub diagnostics: Vec<Diagnostic>,
    pub coverage: CoverageInfo,
    pub truncated: bool,
}
pub struct AnalysisRequest { pub uri: String, pub source: String, pub version: i64 }
pub struct Explanation { pub title: String, pub detail: String, pub range: Option<SourceRange>,
                         pub doc_ids: Vec<String> }
pub struct FormatRequest { pub source: String, pub options: serde_json::Value }
pub struct FormatOutcome { pub formatted: String, pub changed: bool,
                           pub diagnostics: Vec<Diagnostic>, pub partial: bool }
pub struct FormatCheck { pub changed: bool, pub diagnostics: Vec<Diagnostic> }
```

## Adapter boundaries

| Adapter | Implements | Backend boundary |
|---|---|---|
| `atlas.rs` | `DocumentationSource`, `ResourceProvider` | `strudel_atlas::{Entity, search_entities, export::entity_json}`, embedded `generated/dataset.json`; no CLI, no `fetch_url` |
| `tree_sitter.rs` | `SyntaxParser` | `tree_sitter_strudel::{LANGUAGE, NODE_TYPES, HIGHLIGHTS_QUERY, LOCALS_QUERY}` + `tree_sitter::Parser` |
| `lsp.rs` | `LanguageAnalyzer` | stdio LSP child process; Content-Length framing; capability negotiation |
| `formatter.rs` | `Formatter` | persistent Node child process speaking newline-delimited JSON |

The MCP crate constructs these adapters from configuration and injects them as
trait objects into tool handlers. Any adapter can be replaced or disabled
without changing domain types or tool schemas.

## Invariants

1. No arbitrary code execution: source text is only parsed or analyzed.
2. No network calls from tools.
3. Payload limits on source length, node count, search limit, and result size.
4. No diagnostic is reported as success; no error is reported as an empty hit.
5. Descriptions such as verification status and grammar coverage are surfaced,
   not hidden.
