# strudel-mcp 0.2.0 (release candidate)

## Summary

Second release of the stdio MCP server for Strudel language intelligence.
Reuses Strudel Atlas (`=0.2.0` pinned from crates.io), tree-sitter-strudel
3.0.2, strudel-lsp-server 1.9.4 and strudel-formatter 0.3.1, all declaring
AGPL-3.0-or-later. Adds Tier 1–3 live-coding intelligence and the opt-in
Tier 4 A1 muted runtime client on top of `v0.1.0`. The distribution is the
staged directory `dist/strudel-mcp/`.

## Source offer

This project is AGPL-3.0-or-later. The corresponding source is available at:

https://github.com/PedroZappa/strudel-mcp

The full license text is included as `LICENSE`. `THIRD_PARTY_NOTICES.md` lists
the declared licenses of the resolved Rust and npm dependency graph, and
`licenses/INDEX.md` indexes the collected third-party license text files.
Upstream Atlas, tree-sitter, strudel-lsp-server and strudel-formatter notices
and attribution are preserved in the repository and in the embedded Atlas
resources. The source URL is also recorded in crate metadata (`repository`) and
in the binary's startup log on stderr.

## Requirements

- Rust-built binary: `strudel-mcp` (Linux x64 verified; C compiler required to
  build from source because tree-sitter compiles C at build time).
- Optional Node backends: Node 24/26 and the pinned packages in `package.json`.
  Run `npm ci` in the installed directory before using validation, diagnostics,
  explain, format or LSP-backed tools. `resources/formatter_bridge.js` is
  included.
- Override backend locations with:
  - `STRUDEL_MCP_LSP_COMMAND`
  - `STRUDEL_MCP_NODE_RUNTIME`
  - `STRUDEL_MCP_FORMATTER_BRIDGE`
  - `STRUDEL_MCP_ATLAS_DATA_ROOT` (optional fallback)
  - `STRUDEL_MCP_MAX_SOURCE_BYTES`, `STRUDEL_MCP_MAX_NODES`,
    `STRUDEL_MCP_MAX_SEARCH_LIMIT`
  - `STRUDEL_MCP_CONTEXT_FILE` (opt-in live editor snapshot, default off)
  - `STRUDEL_MCP_RUNTIME_ENDPOINT` and `STRUDEL_MCP_RUNTIME_GRANT_FILE`
    (opt-in muted runtime evaluation, default off)
- Example client config: `examples/opencode/opencode.jsonc` (replace
  `/path/to/strudel-mcp/target/debug/strudel-mcp` with the installed binary
  path).

## Capabilities

- Tools (14): `strudel_lookup`, `strudel_inspect`, `strudel_parse_mini`,
  `strudel_pattern_structure`, `strudel_find_examples`, `strudel_api_metadata`,
  `strudel_validate`, `strudel_diagnostics`, `strudel_explain`,
  `strudel_complete`, `strudel_symbols`, `strudel_code_actions`,
  `strudel_pattern_events`, `strudel_format`.
- Resources: `strudel://atlas/overview`, bounded domain collections including
  `strudel://atlas/guides`, the `strudel://atlas/entities/{id}` template, and
  three opt-in session resources `strudel://session/{buffer,selection,diagnostics}`.
- Prompts (9): explain, debug, create, optimize, translate, explore-mini-notation,
  evolve-live-pattern, explain-guide-concept and diagnose-live-context workflows.
  All route through the server's tools and resources.

## Verification

Record the exact commands and results for the final release commit here before
tagging. Baseline on the 0.2.0 working tree (2026-12-28): `NO_COLOR=1 make verify`
passed (`make check` — 90 tests, 0 failed, including real npm-backed
LSP/formatter integration tests and raw stdio protocol tests — plus
`cargo build --release --locked -p strudel-mcp`).

## Known limitations

- Semantic mini-notation AST/timing evaluation remains deferred pending an
  upstream headless adapter (ROADMAP R-07/R-14); mini tools are syntax-only
  with provenance-tagged Atlas operator docs.
- The opt-in muted runtime requires a companion `strdl-nvim` grant and listener;
  `strudel_pattern_events` returns `backend_unavailable` when unconfigured.
  Operator wizard verdicts and residual-risk acceptance for A1 are tracked in
  ROADMAP R-16.
- Windows and macOS builds are not yet verified.

## Legal

AGPL-3.0-or-later. Legal review under D-04/D-10 is required before publication.
