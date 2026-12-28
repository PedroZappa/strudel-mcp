# Live-coding intelligence roadmap

**Owner:** this document owns the planned expansion of `strudel-mcp` beyond the
`0.1.0` release for live coding with Strudel and integration with the sibling
projects in `../`. [`ROADMAP.md`](../../ROADMAP.md) is the short active index;
this file holds the tier detail, exit criteria and boundaries.

## Current evidence

- MCP (branch `dev`, 2026-12-28): 14 tools, 12 bounded Atlas domains +
  `guides` + `strudel://atlas/entities/{id}`, 3 opt-in session context
  resources (`strudel://session/{buffer,selection,diagnostics}`) and 9
  tool-grounded prompts, with `strudel-atlas =0.2.0` (979 entities, 327
  guides). Evidence: [`../protocol/tools.md`](../protocol/tools.md),
  [`../protocol/prompts.md`](../protocol/prompts.md) and
  [`RUNTIME_A1_PLAN.md`](RUNTIME_A1_PLAN.md) (Phase 2 check).
- `tree-sitter-strudel 3.0.2` already exposes `mini_*` CST nodes inside strings
  and templates; `strudel_inspect` returns them under `mini_notation`.
- `strudel-lsp-server 1.9.4` implements ~20 LSP capabilities; this server
  uses diagnostics, hover and signature help.
- `strudel-formatter 0.3.1` implements `format`, `formatRange` and `check`;
  the Node bridge currently exposes only `format` and `check`.
- `strdl-nvim` has an opt-in MCP client (`tools/call` lookup/inspect,
  `resources/list`, `resources/read`, `:StrdlMcpDoc`) with a passing 11/11
  manual walk (2026-12-26). ADR-0064 requires a new ADR before adding tools
  to that client. LSP `K` hover remains authoritative in Neovim.

## Boundaries (enforced in every tier)

1. Reuse Atlas, tree-sitter, LSP and formatter; no second parser, semantic
   engine, documentation database or formatter implementation.
2. No arbitrary execution of user Strudel/JavaScript in the MCP process;
   static tools remain inspection-only. The sole runtime path is the opt-in,
   muted, isolated helper endpoint accepted in D-12 and bounded by
   [`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md); no other
   runtime evaluation is authorized.
3. No runtime network requests; stdout is JSON-RPC only, logs go to stderr.
4. Explicit error responses and bounded payloads; never turn a failure into a
   successful empty result.
5. MCP-specific types stay out of `strudel-core`; integration adapters remain
   behind traits and independently testable.
6. Neovim keeps its LSP for editor language features. MCP is the AI-client
   intelligence layer plus opt-in reference/doc browsing; do not make
   `strdl-nvim` an MCP client for capabilities its LSP already provides.
7. Exact dependency pins, AGPL-3.0-or-later notices and attribution; no
   dependency installation, Git mutation or network fetch without per-command
   operator approval.

## Tier 1 — Atlas, mini CST and formatter completeness (R-11)

**Status:** implemented and verified on 2026-12-26; see
[`../archive/R-11-2026-12-26.md`](../archive/R-11-2026-12-26.md). Low risk,
additive, no new dependencies. Exit criteria for each item include
deterministic unit/stdio tests and updated `docs/protocol/tools.md`.

1. **`strudel_find_examples`** — ranked example search from
   `DocumentationSource::find_examples` (Atlas `ExampleRef`: `id`, `name`,
   `code`), bounded by `max_search_limit`, with `dataset_version` and
   `source: "strudel-atlas"`.
2. **`strudel_api_metadata`** — typed entity record from
   `DocumentationSource::get` (`DocEntry`: full `details`, `sources`,
   `relationships`, `verification`, `version`), with explicit not-found error
   and provenance surfaced.
3. **`strudel_parse_mini` and `strudel_pattern_structure`** — syntax-only mini
   notation structure derived from `tree_sitter_strudel`'s `mini_pattern` CST
   (already exposed by `TreeSitterParser`), satisfying the syntax part of R-07
   without a competing parser. Responses must state `syntax_only: true`,
   `has_errors`, `truncated`, and must not claim timing, pitch or evaluation.
   Semantic mini AST remains deferred in R-07 pending an upstream headless
   adapter.
4. **`format_range` mode in `formatter_bridge.js`** and an optional UTF-16
   `range` parameter on `strudel_format`, delegating to
   `strudel-formatter.formatRange`, with explicit safe-range diagnostics.
5. **Live-coding prompts** — extend `docs/protocol/prompts.md` and
   `crates/strudel-mcp/src/prompts.rs` with workflows that route through the
   new tools and `strudel://atlas/guides` (evolve/transform a pattern, diagnose
   a live pattern, explain a guide concept alongside source inspection).

Neovim exposure of any new tool requires a new ADR in `strdl-nvim` per
ADR-0064; this server does not modify that plugin.

## Tier 2 — LSP-backed tools for AI clients (R-12)

**Status:** implemented and verified on 2026-12-26; see
[`../archive/R-12-2026-12-26.md`](../archive/R-12-2026-12-26.md). Implemented
`strudel_complete`, `strudel_symbols` and `strudel_code_actions`; definition,
references and semantic-token projections remain optional future additions.

Add MCP tools over the existing `LanguageAnalyzer` trait for selected LSP
capabilities: completion, document/workspace symbols, code actions, and
optionally definition/references/semantic tokens. Keep responses bounded and
structured, with fake-LSP and real-LSP tests. Do not expose these to Neovim
through MCP, since its LSP already provides them. Requires operator approval
before implementation.

## Tier 3 — Opt-in live editor context bridge (R-13)

**Status:** MCP side implemented and verified on 2026-12-26 (D-11); see
[`../archive/R-13-2026-12-26.md`](../archive/R-13-2026-12-26.md) and
[`SESSION_CONTEXT_HANDOFF.md`](SESSION_CONTEXT_HANDOFF.md) for the `strdl-nvim`
writer contract. A human-visible workflow now exists, so an opt-in manual
wizard is recommended once the Neovim writer lands.

Biggest live-coding win, highest cross-project cost. Neovim publishes a bounded
read-only snapshot (active URI, version, cursor, visual selection, diagnostics,
selected pattern text) to a local context provider; MCP exposes dynamic
resources such as `strudel://session/buffer` and
`strudel://session/selection`, plus session-aware prompts. Requires:
- explicit ADRs in `strudel-mcp` and `strdl-nvim`,
- default-off opt-in matching `editor.mcp.enable = false`,
- no secrets, no arbitrary file reads, no code execution, strict payload bounds,
- deterministic tests using injected context plus an opt-in manual wizard walk.

## Tier 4 — Isolated runtime and semantic mini analysis (R-14)

**Status:** D-12 accepted by the operator on 2026-12-26 for A1 (muted,
isolated helper endpoint); B2 static provenance-tagged enrichment and A4
(runtime stays in `strdl-nvim`) are done; A1 phases 0–3 are implemented and
verified on 2026-12-27. Operator wizard verdicts and residual-risk acceptance
remain outstanding (ROADMAP R-16); see [`TIER4_DESIGN.md`](TIER4_DESIGN.md),
[`RUNTIME_A1_PLAN.md`](RUNTIME_A1_PLAN.md) and
[`../architecture/decisions.md`](../architecture/decisions.md) (D-12). The
upstream headless mini adapter (B1) remains deferred in ROADMAP R-14.

Runtime evaluation stays in a separate isolated subsystem with explicit
security requirements; semantic mini-notation AST/timing still needs a
documented upstream headless adapter rather than a reimplementation. Not on
the critical path.

## Verification policy

Every tier keeps `make check` and `make verify` green, adds failing-before /
passing-after regression tests for bug fixes, and records exact commands and
results in the archive when closed. Real-client compatibility remains an opt-in
manual check, never part of the required gate.
