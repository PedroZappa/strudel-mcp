# Changelog

All notable changes to this project are documented here. The format follows
Keep a Changelog; the project is licensed AGPL-3.0-or-later.

### Planning

- `Makefile` canonical gate (`make check`, `make build-release`, `make package`,
  `make verify`), a release-notes template, and the Phase 6 release plan.
- `STRUDEL_MCP_*` environment overrides for LSP command, Node runtime,
  formatter bridge, limits and optional Atlas data root.
- `THIRD_PARTY_NOTICES.md` inventory of declared Rust and npm licenses,
  included in the staged release package.

## Unreleased

### Added

- Phase 0 ecosystem investigation, architecture and integration documents,
  decision log, tool schemas, testing strategy and root roadmap.
- Phase 1 three-crate workspace with AGPL license, lockfile, domain models,
  error taxonomy, object-safe integration traits, backend configuration and
  generated tool-schema tests.
- Phase 2 stdio MCP server with `strudel_lookup` backed by embedded Atlas data
  and `strudel_inspect` backed by tree-sitter-strudel, plus raw stdio protocol
  tests and an OpenCode configuration example. OpenCode reports `strdl`
  connected.
- Opt-in OpenCode compatibility wizard with a pure escalating catalog,
  self-contained fixtures, JSONL verdict handoff and a procedure manual. Cases
  now include a paste-ready task, explicit pass/fail criteria, and TTY-aware
  colored output matching the sibling Strudel scripts.
- Adapted the Atlas adapter to upstream `Atlas::from_json` and its new
  `Entity::Generic` variant, removing the local ID/alias index.
- Fixed an operator-reported `large_inspect` failure: child nodes were stored
  twice in the CST, turning a 20 KB source into a 194 MB response. `fields` now
  stores indices into `children`, the request node limit is authoritative, and
  the default is 1000 nodes. The same request now returns 495 KB in 0.04 s with
  `truncated: true`; a regression test guards the bound. The operator re-ran
  all three stress cases; every wizard case now has a passing verdict.
- Phase 3 language intelligence: pinned npm backends, stdio LSP client with
  diagnostics/hover/signature help, Node formatter bridge, and the
  `strudel_validate`, `strudel_diagnostics`, `strudel_explain` and
  `strudel_format` tools. Real npm-backed integration tests verify all four.
- Phase 4 Atlas resources: bounded domain collections, an entity URI template,
  and an overview exposing dataset version and source attribution. Resources
  are verified over stdio JSON-RPC.
- Phase 5 AI workflows: six deterministic prompts that route through the
  server's tools and resources, with typed arguments and a pure prompt-text
  module. Prompt discovery and retrieval are verified over stdio JSON-RPC.
