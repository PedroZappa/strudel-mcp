# Tool contracts

Status: implemented across Phases 2–5. Schemas are generated from Rust types
with `schemars` (JSON Schema 2020-12). Examples below are illustrative JSON,
not normative schema text.

Atlas is AGPL-3.0-or-later and pinned from crates.io at `=0.2.0`. The stdio server exposes six tools: `strudel_lookup`,
`strudel_inspect`, `strudel_validate`, `strudel_diagnostics`, `strudel_explain`
and `strudel_format`. All tools return structured JSON; none returns
unstructured prose as its primary result.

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
- Grammar gaps (`&&`, `||`, `??`, `%`, `**`, rest/spread, loops, classes, etc.)
  are reported in `coverage.unsupported_constructs`; a parse error must not be
  described as "invalid Strudel" without that context.
- No node is evaluated; no Strudel code is executed.

## Implemented in Phase 3

| Tool | Backend | Notes |
|---|---|---|
| `strudel_validate` | `LanguageAnalyzer` (LSP) | Returns `valid` plus structured diagnostics |
| `strudel_diagnostics` | `LanguageAnalyzer` (LSP) | Pull diagnostics when advertised, otherwise `publishDiagnostics` |
| `strudel_explain` | `LanguageAnalyzer` (LSP) | Hover and signature help at an optional UTF-16 position |
| `strudel_format` | `Formatter` (Node bridge) | Full-document formatting only |

## Deferred tools

| Tool | Phase | Backend | Status / constraint |
|---|---|---|---|
| `strudel_find_examples` | 4 | `DocumentationSource` | Atlas example entities |
| `strudel_api_metadata` | 4 | `DocumentationSource` | Atlas records; surface provenance |
| `strudel_pattern_structure` | 7 | future `MiniNotationParser` | Blocked: no upstream headless mini AST |
| `strudel_parse_mini` | 7 | future `MiniNotationParser` | Do not implement a competing parser |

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
```

Reads are targeted and bounded: domain resources return compact summaries
limited by `max_search_limit`, and the entity template returns one full record.
`strudel://atlas/overview` exposes the dataset version, per-domain counts and
the embedded source catalog with license/attribution. No resource dumps the
full dataset by default.

`strudel_find_examples` and `strudel_api_metadata` remain deferred; the
resource surface does not replace those tools. Phase 5 prompts
(`explain_strudel_code`, `debug_strudel_pattern`, `create_strudel_pattern`,
`optimize_strudel_expression`, `translate_musical_idea`,
`explore_mini_notation`) are documented in [`prompts.md`](prompts.md) and
always instruct agents to call these tools and resources rather than rely on
pretrained knowledge.
