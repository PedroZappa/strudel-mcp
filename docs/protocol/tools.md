# Tool contracts

Status: implemented across Phases 2–5. Schemas are generated from Rust types
with `schemars` (JSON Schema 2020-12). Examples below are illustrative JSON,
not normative schema text.

Atlas is AGPL-3.0-or-later and pinned from crates.io at `=0.2.0`. The stdio
server exposes fourteen tools: `strudel_lookup`, `strudel_inspect`,
`strudel_parse_mini`, `strudel_pattern_structure`, `strudel_find_examples`,
`strudel_api_metadata`, `strudel_validate`, `strudel_diagnostics`,
`strudel_explain`, `strudel_complete`, `strudel_symbols`,
`strudel_code_actions`, `strudel_pattern_events` and `strudel_format`.
All tools return structured JSON;
none returns unstructured prose as its primary result.

OpenCode prefixes tools with the configured server name. With a server named
`strudel`, `strudel_lookup` appears as `strudel_strudel_lookup`; choose the
server name accordingly (for example `strdl` yields `strdl_strudel_lookup`).

## `strudel_lookup`

**Responsibility.** Ranked lookup of Strudel documentation and API reference
entries from Atlas. No code execution, no network access.

**Input**

```json
{
  "type": "object",
  "properties": {
    "query": { "type": "string", "minLength": 1, "maxLength": 200,
               "description": "Name, alias, symbol, or keyword to find" },
    "limit": { "type": "integer", "minimum": 1, "maximum": 50, "default": 10 },
    "entity_type": { "type": "string", "enum": ["function", "method",
      "mini_notation_operator", "mini_notation_construct", "package",
      "audio", "music_theory", "concept", "example"], "description": "Optional type filter" },
    "category": { "type": "string" },
    "package": { "type": "string" },
    "tag": { "type": "string" }
  },
  "required": ["query"],
  "additionalProperties": false
}
```

**Output**

```json
{
  "type": "object",
  "properties": {
    "query": { "type": "string" },
    "results": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "id": { "type": "string" },
          "name": { "type": "string" },
          "entity_type": { "type": "string" },
          "summary": { "type": ["string", "null"] },
          "score": { "type": "integer" },
          "match_kind": { "type": "string" },
          "package": { "type": ["string", "null"] },
          "verification": { "type": "string" }
        },
        "required": ["id", "name", "entity_type", "score", "match_kind", "verification"]
      }
    },
    "returned": { "type": "integer" },
    "source": { "type": "string", "const": "strudel-atlas" },
    "dataset_version": { "type": "string" }
  },
  "required": ["query", "results", "returned", "source"]
}
```

**Behavior and errors**

- Empty query or unknown filter value → protocol `invalid_params`.
- No matches → success with `results: []`; this is not an error.
- Atlas data unavailable → tool-level error with code `lookup_backend_unavailable`.
- Results carry `verification`; all current Atlas entries are
  `documentation_derived`, so consumers must not treat them as source-verified.

Example result:

```json
{"query":"gain","results":[{"id":"method.gain","name":"gain","entity_type":"method",
"summary":"Set pattern gain","score":900,"match_kind":"exact_name",
"package":"core","verification":"documentation_derived"}],
"returned":1,"source":"strudel-atlas","dataset_version":"0.2.0"}
```

## `strudel_inspect`

**Responsibility.** Parse Strudel source into a structured syntax tree with
syntax diagnostics and explicit grammar coverage. Mini-notation is included as
a CST reached through the `pattern` field; no evaluation is performed.

**Input**

```json
{
  "type": "object",
  "properties": {
    "source": { "type": "string", "minLength": 1, "maxLength": 65536 },
    "include_text": { "type": "boolean", "default": true,
                      "description": "Include source text for each node" },
    "max_nodes": { "type": "integer", "minimum": 1, "maximum": 20000, "default": 1000 }
  },
  "required": ["source"],
  "additionalProperties": false
}
```

**Output**

```json
{
  "type": "object",
  "properties": {
    "root": { "type": "object", "description": "StructuredNode tree" },
    "diagnostics": { "type": "array", "items": { "type": "object" } },
    "mini_notation": {
      "type": "array",
      "description": "CST views of mini_pattern nodes, structural only",
      "items": { "type": "object" }
    },
    "coverage": {
      "type": "object",
      "properties": {
        "grammar": { "type": "string" },
        "grammar_version": { "type": "string" },
        "parser_version": { "type": "string" },
        "has_errors": { "type": "boolean" },
        "unsupported_constructs": { "type": "array", "items": { "type": "string" } }
      },
      "required": ["grammar", "grammar_version", "has_errors"]
    },
    "truncated": { "type": "boolean" }
  },
  "required": ["root", "diagnostics", "coverage", "truncated"]
}
```

A `StructuredNode` has: `kind` (string), `named` (boolean), `span`
(byte offsets and byte points), `text` (optional string), `fields`
(map of field name to indices into `children`), and `children` (array of nodes).
Each child appears exactly once in `children`; indices prevent exponential
duplication of nested subtrees.

**Behavior and errors**

- Empty or oversized source → protocol `invalid_params`.
- Syntax errors are returned as diagnostics with `has_errors: true`. This is a
  successful inspection of invalid source, not a hidden failure. The distinction
  is explicit in the response.
- `truncated: true` means `max_nodes` was reached; consumers must not treat the
  tree as complete.
- Grammar gaps (`**`, rest/spread, default imports, loops, classes, etc.) are
  reported in `coverage.unsupported_constructs`; parser `3.0.2` supports `%`,
  `&&`, `||`, `??`, compound assignments, optional calls, and Unicode
  identifiers. A parse error must not be described as "invalid Strudel" without
  that context.
- No node is evaluated; no Strudel code is executed.

## `strudel_parse_mini` and `strudel_pattern_structure`

**Responsibility.** Syntax-only mini-notation structure derived from
`tree_sitter_strudel`'s `mini_pattern` CST (no competing parser, no evaluation).

**Input** (both tools): `source` (mini-notation text, 1..=65536 bytes),
`include_text` (default `true`), `max_nodes` (1..=20000, default `1000`);
`strudel_pattern_structure` also accepts `include_docs` (default `false`).

**Output**
- `strudel_parse_mini`: `source`, `syntax_only: true`, `patterns` (outermost
  `mini_pattern` `StructuredNode` trees with byte offsets rebased to the mini
  source), `diagnostics`, `truncated`, `grammar_version`.
- `strudel_pattern_structure`: `source`, `syntax_only: true`,
  `grammar_version`, `step_count`, `rest_count`, `has_polymeter`,
  `has_euclidean`, `has_choice`, `has_stack`, `has_subsequence`, `max_depth`,
  `node_counts`, `semantic_limits`, `diagnostics`, `truncated`, and
  `operator_docs` when `include_docs: true`.

`semantic_limits` always states the explicit non-goals: no pitch or note
identity, no timing/duration/event order, no dynamic or unknown sample
identity, and no execution or audition. When `include_docs: true`,
`operator_docs` maps observed `mini_*` node kinds to authoritative Atlas
`mini_notation_operator` records (`doc_id`, `name`, `symbol`, `semantics`,
`verification`, `sources`) via a static cross-reference table; Atlas
`parser_mappings` are empty in `0.2.0`. Missing Atlas operator records produce
explicit internal errors rather than silent omissions.

Neither tool evaluates timing, pitch, samples, randomness or event order.
Semantic mini-notation AST remains deferred (R-07/R-14) pending an upstream
headless adapter.

## `strudel_find_examples` and `strudel_api_metadata`

- `strudel_find_examples`: uses `DocQuery` input (same bounds as
  `strudel_lookup`) and returns `query`, `results` (`ExampleRef`: `id`, `name`,
  `code`), `returned`, `source: "strudel-atlas"` and `dataset_version`.
- `strudel_api_metadata`: input `{"id": "<canonical id or alias>"}` (1..=200
  bytes). Returns `source`, `dataset_version` and `entry` (`DocEntry` with full
  `details`, `sources`, `relationships`, `verification`, `version`); an unknown
  id is a protocol `invalid_params` error. All Atlas entries are
  `documentation_derived`.

## Tier 2 — LSP-backed tools for AI clients

All three tools take the same `AnalysisRequest` as `strudel_explain` (`uri`,
`source`, `version`, optional UTF-16 `position`), are gated on the LSP's
advertised capabilities, and cap results at `max_search_limit` (default 50)
with `truncated: true` when the backend returns more. They never apply edits
and never execute Strudel code. Neovim keeps its own LSP authoritative; these
tools exist for AI clients such as OpenCode.

- `strudel_complete`: `textDocument/completion` → `items` (`label`, `kind`,
  `detail`, `documentation`, `deprecated`, UTF-16 `replacement` range),
  `truncated`, `is_incomplete`.
- `strudel_symbols`: `textDocument/documentSymbol` → flattened `symbols`
  (`name`, `kind`, `depth`, `range`, `selection_range`), `truncated`.
- `strudel_code_actions`: `textDocument/codeAction` → `actions` (`title`,
  `kind`, `diagnostics`, `edit_count`), `truncated`. Edits are counted only.

Malformed backend responses and unavailable capabilities return explicit
`backend_failed` or `unsupported` tool errors, never empty success results.

## `strudel_pattern_events` (Tier 4 A1, D-12)

Opt-in muted runtime evaluation through `strdl-nvim`'s dedicated helper
listener (ADR-0083). Requires `STRUDEL_MCP_RUNTIME_ENDPOINT` (literal
`127.0.0.1:<port>`) and a private `0600` grant file at
`STRUDEL_MCP_RUNTIME_GRANT_FILE` (or
`$XDG_RUNTIME_DIR/nvim/strdl-mcp-runtime/grant.json`)
written by `:StrdlGrantMcpEval` with ≤ 60 s absolute expiry. Never executes
user code in this process and never starts audio.

Input: `source` (1..=65536 bytes), `max_events` (1..=200, default 200),
`max_ms` (1..=5000, default 2000).

Output: `evaluated: true`, `audible: false`, `runtime_version`, `events`
(`onset`, `cycle`, `value`, `kind`, `duration`; bounded count and string
lengths), `cycle_duration`, `truncated`, `network_samples_blocked`.

Errors are tool-level and explicit: `backend_unavailable` when no endpoint or
grant exists or consent expired; `backend_failed` with `network_samples_blocked`
for static prefilter rejection, `sandbox_failure` for rejected playback
entrypoints, and timeout/malformed-response reasons. Never returns an empty
success when evaluation was blocked or failed.

## Implemented in Phase 3, Tiers 1, 2 and 4 A1

| Tool | Backend | Notes |
|---|---|---|
| `strudel_validate` | `LanguageAnalyzer` (LSP) | Returns `valid` plus structured diagnostics |
| `strudel_diagnostics` | `LanguageAnalyzer` (LSP) | Pull diagnostics when advertised, otherwise `publishDiagnostics` |
| `strudel_explain` | `LanguageAnalyzer` (LSP) | Hover and signature help at an optional UTF-16 position |
| `strudel_format` | `Formatter` (Node bridge) | Full-document or optional UTF-16 `range` formatting |
| `strudel_find_examples` | `DocumentationSource` (Atlas) | Ranked `ExampleRef` results |
| `strudel_api_metadata` | `DocumentationSource` (Atlas) | Full `DocEntry` by ID or alias |
| `strudel_parse_mini` | `SyntaxParser` (tree-sitter) | Syntax-only mini-notation CST |
| `strudel_pattern_structure` | `SyntaxParser` (tree-sitter) | Condensed syntax-only structural summary |
| `strudel_complete` | `LanguageAnalyzer` (LSP) | Bounded completion candidates |
| `strudel_symbols` | `LanguageAnalyzer` (LSP) | Bounded flattened document symbols |
| `strudel_code_actions` | `LanguageAnalyzer` (LSP) | Bounded code action summaries; no edits applied |
| `strudel_pattern_events` | `PatternRuntime` (loopback) | Opt-in muted runtime events; `audible: false` enforced |

`strudel_format` accepts an optional `range:
{"start_utf16": N, "end_utf16": M}` (UTF-16 code units) and delegates to
`strudel-formatter.formatRange`, returning safe-range diagnostics when
applicable. Invalid or out-of-bounds ranges are `invalid_params`.

## Deferred tools

Semantic mini-notation AST and timing evaluation remain deferred (R-07/R-14)
pending a documented upstream headless adapter; do not write a competing parser
or execute user JavaScript inside this server.

## Resources and prompts

Resources were implemented in Phase 4. The namespace is aligned with Atlas's
actual data directories rather than the approximate list in AGENTS.md:

```text
strudel://atlas/overview
strudel://atlas/functions
strudel://atlas/methods
strudel://atlas/mini-notation
strudel://atlas/guides
strudel://atlas/packages
strudel://atlas/examples
strudel://atlas/concepts
strudel://atlas/synthesis
strudel://atlas/effects
strudel://atlas/samples
strudel://atlas/tonal
strudel://atlas/protocols
strudel://atlas/entities/{id}     (template)
strudel://session/buffer
strudel://session/selection
strudel://session/diagnostics
```

Session resources are opt-in and read from the allow-listed snapshot file
configured by `STRUDEL_MCP_CONTEXT_FILE` (see
[`SESSION_CONTEXT_HANDOFF.md`](../development/SESSION_CONTEXT_HANDOFF.md)).
They expose only `uri`, `version`, `language_id`, `cursor`, `selection`,
`pattern_excerpt` (≤ 16 KB), `diagnostics` (≤ 50), `captured_at_ms` and
`source: "editor-context"`. Missing, stale (> 30 s), malformed or unknown
fields produce explicit errors — never empty results. No other files are
read, and no code is executed.

Reads are targeted and bounded: domain resources return compact summaries
limited by `max_search_limit`, and the entity template returns one full record.
`strudel://atlas/overview` exposes the dataset version, per-domain counts and
the embedded source catalog with license/attribution. No resource dumps the
full dataset by default.

Eight prompts (`explain_strudel_code`, `debug_strudel_pattern`,
`create_strudel_pattern`, `optimize_strudel_expression`,
`translate_musical_idea`, `explore_mini_notation`, `evolve_live_pattern`,
`explain_guide_concept`) are documented in [`prompts.md`](prompts.md) and
always instruct agents to call these tools and resources rather than rely on
pretrained knowledge.
