# Changelog

All notable changes to this project are documented here. The format follows
Keep a Changelog; the project is licensed AGPL-3.0-or-later.

## [Unreleased]

- Raised `strudel-atlas` to `=0.2.1` for normalized live-docs export and
  A-13/A-16 fact alignment; aligned `OPERATOR_DOCS` with the 17 mapped mini
  operators and added the Kabelsalat `S` fact via Atlas.
- Added ubuntu-latest CI (`.github/workflows/ci.yml`) running `npm ci` plus
  `make verify`; replaced silent backend skips in `phase3_real.rs` with hard
  errors.
- Hardened `FileContextProvider` with `O_NOFOLLOW|O_CLOEXEC` descriptor reads
  and uid/mode/size validation; removed local path leakage from client-facing
  errors and added symlink and insecure-mode regression tests.
- Capped `TreeSitterParser::convert` at depth 256 with `truncated` reporting;
  returned `wait_for_diagnostics` results for push-only LSP backends; added
  `resource_not_found` stdio regression coverage.
- Extended `scripts/bench.mjs` with artifact provenance, startup breakdown and
  `--out` reporting; stored `benchmarks/baseline.json` (advisory, no budget).

## [0.2.1] - 2026-12-28

- Coordinated backend pin refresh: `tree-sitter-strudel` to `=3.0.2` in
  `crates/strudel-integrations/Cargo.toml` / `Cargo.lock`, with
  `GRAMMAR_VERSION = "3.0.2"` in `crates/strudel-integrations/src/tree_sitter.rs`;
  `strudel-lsp-server` to `1.9.4` and `strudel-formatter` to `0.3.1` in
  `package.json` / `package-lock.json`, deduplicated onto a single
  `tree-sitter-strudel@3.0.2` in the npm tree; `THIRD_PARTY_NOTICES.md` and
  current-state documentation updated to match. `strudel-atlas` stays `=0.2.0`
  and the private `strudel-mcp-backends` package stays `0.1.0`.
- `tree-sitter-strudel@3.0.2` is a major CST release with no new named node
  types: `assignment_expression` exposes an `operator` field,
  `binary_expression.operator` widens to `%`, `&&`, `||` and `??`, and compound
  assignments, optional calls/chains and Unicode identifiers parse natively.

### Fixed

- Closed host-expression parser and formatting gaps: `strudel-formatter@0.3.1`
  emits `assignment_expression.operator` and preserves `?.` tokens rather than
  corrupting compound assignments and optional chaining; the pinned
  `strudel-lsp-server@1.9.4` regenerates its real corpus to 484 clean parses /
  0 parser gaps, closing the former `filterHaps`/`register` gaps alongside the
  `%`, `??`, `&&`, `||`, `?.` and non-ASCII identifier failures.

### Verification

- `NO_COLOR=1 make check` passed on the refreshed pins: `cargo fmt --check`,
  `cargo check --workspace --all-targets --locked`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, and
  `cargo test --workspace --locked` (92 tests, 0 failed, including real
  npm-backed LSP/formatter integration tests and raw stdio protocol tests).
- Read-only checks confirmed the Rust and npm manifests, lockfiles,
  `GRAMMAR_VERSION`, `THIRD_PARTY_NOTICES.md` and current-state docs agree on
  `3.0.2` / `1.9.4` / `0.3.1`; archive and historical release records are
  unchanged.


## [0.2.0] - 2026-12-28

### Added

- Tier 4 A1 opt-in muted runtime evaluation (R-14, D-12 / ADR-0083):
  `strudel_pattern_events` with `PatternRuntime` trait,
  `UnavailablePatternRuntime`, `LoopbackPatternRuntime` reading a private
  `0600` grant with `O_NOFOLLOW`/`fstat` checks, literal loopback endpoint
  config, bounded NDJSON protocol and explicit error mapping. Never executes
  code in-process or starts audio; static tools remain functional when the
  runtime is not configured.
- A1 audit hardening: strict `127.0.0.1:<1..65535>` endpoint grammar, `fstat`
  uid/regular-file/mode checks on the `0600` grant fd, bounded response line
  reads via `BufReader::take`, required `truncated` and
  `network_samples_blocked` booleans and finite/bounded event fields, default
  grant path aligned with `strdl-nvim`'s `$XDG_RUNTIME_DIR/nvim` dir.
- Tier 4 B2 static provenance-tagged mini enrichment (R-14):
  `strudel_pattern_structure` now always reports `semantic_limits` and, with
  `include_docs: true`, maps observed `mini_*` CST nodes to authoritative
  Atlas `mini_notation_operator` records (`doc_id`, `symbol`, `semantics`,
  `verification`, `sources`). No pitch, timing, dynamic sample identity or
  runtime evaluation is claimed; A4 keeps runtime in `strdl-nvim`.
- Tier 3 opt-in live editor context bridge (R-13, D-11): bounded snapshot
  provider reading only `STRUDEL_MCP_CONTEXT_FILE`, three session resources
  (`strudel://session/{buffer,selection,diagnostics}`), and the
  `diagnose_live_context` prompt. Allow-listed fields, 64 KB/16 KB/50-item
  bounds, 30-second TTL and explicit unavailable/stale/malformed errors;
  companion writer spec in `docs/development/SESSION_CONTEXT_HANDOFF.md`.
- Tier 2 LSP-backed tools (R-12): `strudel_complete`, `strudel_symbols` and
  `strudel_code_actions` behind `LanguageAnalyzer`, bounded by
  `max_search_limit` with explicit `truncated` flags; code actions report
  summaries only and never apply edits. Neovim keeps its LSP authoritative.
- Tier 1 live-coding completeness (R-11): `strudel_find_examples`,
  `strudel_api_metadata`, syntax-only `strudel_parse_mini` and
  `strudel_pattern_structure` from the existing tree-sitter mini CST,
  UTF-16 `format_range` support in `strudel_format`, and two live-coding
  prompts (`evolve_live_pattern`, `explain_guide_concept`); updated
  `explore_mini_notation` to use the new mini tools.
- Official Strudel website guide docs from `strudel-atlas =0.2.0`: new
  `strudel://atlas/guides` resource domain (tutorials, recipes and
  guide-derived concepts), full prose, examples, sources and attribution
  through `strudel://atlas/entities/{id}`, and guide hits in `strudel_lookup`.
- `DocumentationSource::dataset_version`; `strudel_lookup` now reports the
  version from the Atlas manifest (`0.2.0`) instead of a hardcoded string.

### Changed

- Upgraded `strudel-atlas` to `=0.2.0` from crates.io and adapted to
  `export::entity_json` returning `Result<String, serde_json::Error>`.
  The published `v0.1.0` release remains on `=0.1.0`.

## [0.1.0] - 2026-12-22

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
  include a paste-ready task, explicit pass/fail criteria, and TTY-aware
  colored output matching the sibling Strudel scripts.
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
- Phase 6 distribution: `make package` stages the release binary, LICENSE,
  README, CHANGELOG, pinned npm manifests, formatter bridge, OpenCode example,
  release notes and third-party notices under `dist/strudel-mcp/`.
- `STRUDEL_MCP_*` environment overrides for LSP command, Node runtime,
  formatter bridge, limits and optional Atlas data root.
- `THIRD_PARTY_NOTICES.md` and `scripts/collect_license_texts.py` (`make
  license-texts`), staging 130 license text sets with an `licenses/INDEX.md`
  inventory in the release package.
- `repository` metadata in all crates and a startup source-offer log on stderr,
  so the corresponding-source URL appears in binary metadata.

### Changed

- Pinned `strudel-atlas =0.1.0` from crates.io, replacing the sibling path
  dependency; a clean-checkout `make check` passes without the Atlas checkout.
- Adapted the Atlas adapter to upstream `Atlas::from_json` and its
  `Entity::Generic` variant, removing the local ID/alias index.
- Upgraded `tree-sitter-strudel` to `=2.2.1`, `strudel-lsp-server` to `1.8.0`
  and `strudel-formatter` to `0.2.0`. Every AGPL component in the Rust and npm
  graphs now declares AGPL-3.0-or-later, matching `strudel-atlas` and
  `strudel-mcp`; the npm tree deduplicates onto `tree-sitter-strudel@2.2.1`.
- Simplified `Makefile` format targets to `cargo fmt --all` now that the
  workspace has no external path dependency.

### Fixed

- Eliminated silent backend failures: invalid `STRUDEL_MCP_*` limits and
  `RUST_LOG` now report the offending value; malformed LSP/formatter responses,
  hover/signature failures and Atlas resource serialization errors return
  explicit errors instead of empty results; `publishDiagnostics` warnings go to
  stderr.
- Added strict validation of analysis URIs/versions, bounded LSP response
  framing, UTF-8-safe byte-offset conversion and informative wizard error
  reporting for missing binaries, timestamps and malformed JSONL result files.
- LSP diagnostics now advertise pull-diagnostics support during `initialize`,
  so repeated `strudel_validate`/`strudel_diagnostics` calls on the same URI
  cannot consume a stale `publishDiagnostics` notification from `didClose`.
  A real-backend regression test covers consecutive calls with different
  sources.
- Operator-reported `large_inspect` failure: child nodes were stored twice in
  the CST, turning a 20 KB source into a 194 MB response. `fields` now stores
  indices into `children`, the request node limit is authoritative, and the
  default is 1000 nodes. The same request now returns 495 KB in 0.04 s with
  `truncated: true`; a regression test guards the bound. The operator re-ran
  all three stress cases; every wizard case now has a passing verdict.
