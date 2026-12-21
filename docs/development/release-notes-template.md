# strudel-mcp VERSION

## Summary

State what changed in this release. Keep it short and factual.

## Source offer

This project is AGPL-3.0-or-later. The corresponding source is available at:

https://github.com/PedroZappa/strudel-mcp

The full license text is included as `LICENSE`. `THIRD_PARTY_NOTICES.md` lists
the declared licenses of the resolved Rust and npm dependency graph. Upstream
Atlas, tree-sitter, strudel-lsp-server and strudel-formatter notices and
attribution are preserved in the repository and in the embedded Atlas
resources.

## Requirements

- Rust-built binary: `strudel-mcp`.
- Optional Node backends: Node 24/26 and the pinned packages in
  `package.json`. Run `npm ci` in this directory before using validation,
  diagnostics, explain or format tools.
- Override backend locations with:
  - `STRUDEL_MCP_LSP_COMMAND`
  - `STRUDEL_MCP_NODE_RUNTIME`
  - `STRUDEL_MCP_FORMATTER_BRIDGE`
  - `STRUDEL_MCP_ATLAS_DATA_ROOT` (optional fallback)
  - `STRUDEL_MCP_MAX_SOURCE_BYTES`, `STRUDEL_MCP_MAX_NODES`,
    `STRUDEL_MCP_MAX_SEARCH_LIMIT`

## Capabilities

- Tools: `strudel_lookup`, `strudel_inspect`, `strudel_validate`,
  `strudel_diagnostics`, `strudel_explain`, `strudel_format`.
- Resources: `strudel://atlas/overview`, bounded domain collections, and the
  `strudel://atlas/entities/{id}` template.
- Prompts: explain, debug, create, optimize, translate and explore-mini-notation
  workflows. All route through the server's tools and resources.

## Verification

Record the exact commands and results for this release, using `make check` and
`make build-release` as the canonical gate. Do not claim a check that was not run.

## Known limitations

- Atlas is consumed through a local path dependency in development; the
  release build must switch to a pinned crates.io version once published.
- Mini-notation tools that emit token/AST JSON remain deferred pending an
  upstream headless adapter.
- `strudel_find_examples` and `strudel_api_metadata` remain deferred.
- Windows and macOS builds are not yet verified.

## Legal

AGPL-3.0-or-later. Legal review is required before publication.
