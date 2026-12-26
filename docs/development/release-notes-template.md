# strudel-mcp 0.1.0

## Summary

First public release of the stdio MCP server for Strudel language intelligence.
It reuses Strudel Atlas (`=0.1.0` pinned from crates.io), tree-sitter-strudel
2.2.1, strudel-lsp-server 1.8.0 and strudel-formatter 0.2.0, all declaring
AGPL-3.0-or-later. The distribution is the staged directory
`dist/strudel-mcp/`.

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
  explain or format tools. `resources/formatter_bridge.js` is included.
- Override backend locations with:
  - `STRUDEL_MCP_LSP_COMMAND`
  - `STRUDEL_MCP_NODE_RUNTIME`
  - `STRUDEL_MCP_FORMATTER_BRIDGE`
  - `STRUDEL_MCP_ATLAS_DATA_ROOT` (optional fallback)
  - `STRUDEL_MCP_MAX_SOURCE_BYTES`, `STRUDEL_MCP_MAX_NODES`,
    `STRUDEL_MCP_MAX_SEARCH_LIMIT`
- Example client config: `examples/opencode/opencode.jsonc` (replace
  `/path/to/strudel-mcp/target/debug/strudel-mcp` with the installed binary
  path).

## Capabilities

- Tools: `strudel_lookup`, `strudel_inspect`, `strudel_validate`,
  `strudel_diagnostics`, `strudel_explain`, `strudel_format`.
- Resources: `strudel://atlas/overview`, bounded domain collections, and the
  `strudel://atlas/entities/{id}` template.
- Prompts: explain, debug, create, optimize, translate and explore-mini-notation
  workflows. All route through the server's tools and resources.

## Verification

Verified on the 0.1.0 working tree (re-run on the release commit before
tagging):

- `make verify` (`cargo fmt --all -- --check`, `cargo check --workspace
  --all-targets --locked`, `cargo clippy --workspace --all-targets --locked --
  -D warnings`, `cargo test --workspace --locked`): passed, 59 tests, 0 failed,
  including real npm-backed LSP/formatter integration tests and raw stdio
  protocol tests.
- `make package`: passed; staged binary, notices, license texts and manifests
  under `dist/strudel-mcp/`.
- Clean-checkout `make check` in a copy without `.git`, `target`, `dist` or a
  sibling `strudel-atlas` checkout: passed, 59 tests; `cargo tree -p
  strudel-integrations -i strudel-atlas` reported registry `v0.1.0`.
- `git diff --check`: clean.
- `strings dist/strudel-mcp/strudel-mcp`: includes the source-offer URL.

## Known limitations

- Mini-notation tools that emit token/AST JSON remain deferred pending an
  upstream headless adapter.
- `strudel_find_examples` and `strudel_api_metadata` remain deferred.
- Windows and macOS builds are not yet verified.
- 6 of 136 resolved packages ship no license text file (the three workspace
  crates are covered by root `LICENSE`; `r-efi 7.2.0`, `tree-sitter 0.25.10`
  and `valuable 0.1.1` ship only declared SPDX expressions).

## Legal

AGPL-3.0-or-later. Legal review is required before publication.
