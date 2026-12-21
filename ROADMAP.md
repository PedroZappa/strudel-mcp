# Roadmap — `strudel-mcp`

**Owner:** this document is the short living index of active, blocked and
deferred work. It is not a second specification: every item links to the
document that owns its detail. Completed work is archived, not left in the
active body.

- [`AGENTS.md`](AGENTS.md) owns project identity, phases and engineering rules.
- [`docs/architecture/overview.md`](docs/architecture/overview.md) owns the
  architecture, workspace shape, dependency plan and milestone scope.
- [`docs/architecture/shared-intelligence-api.md`](docs/architecture/shared-intelligence-api.md)
  owns domain types, error mapping and integration traits.
- [`docs/architecture/decisions.md`](docs/architecture/decisions.md) owns D-01
  through D-08 and their current status.
- [`docs/protocol/tools.md`](docs/protocol/tools.md) owns tool schemas and the
  resource namespace.
- [`docs/development/testing.md`](docs/development/testing.md) owns test layers,
  fixtures and the local gate.
- [`docs/archive/ROADMAP-2026-12-21.md`](docs/archive/ROADMAP-2026-12-21.md)
  holds the completed Phase 0 record. Nothing in it is reopened here.

## Status and priorities

- `P0`: release blocker / next milestone. `P1`: high value. `P2`: exploratory or
  upstream-dependent.
- Status: `Proposed` (default), `In progress`, `Blocked`, or `Done`.
- `- [ ]` means exit criteria are not yet met; `- [x]` means they are met and
  evidence is recorded. No item is pre-checked because work has started.
- `Done` requires recorded validation commands and results; implementation
  alone is not completion.
- Agent steps are deterministic code, tests, docs or commands. Operator steps
  are approvals, a human at a terminal, or a human verdict.
- Update this file in the same change that closes an item: move its detail to
  `docs/archive/` and reduce it to one line under **Completed**.

## Current position

Phase 0 is closed. The repository still contains only `AGENTS.md` and `docs/`;
there is no workspace, no implementation and no installed dependency. All
architecture decisions needed for Phase 1 are settled. Phase 1 has **not** been
authorized for implementation.

## Active work

### R-01 — Phase 1: workspace and contracts

- [ ] **Status:** Proposed (P0). Owner authorization to implement is required.
- **Outcome:** buildable workspace, typed domain contracts, error mapping,
  integration traits, tool schemas and test infrastructure.
- **Depends on:** Phase 0 archive; D-01/D-02/D-03/D-04/D-07 settled; D-05/D-06
  as working assumptions.
- **Owner of detail:** `docs/architecture/overview.md` §§4–6,
  `docs/architecture/shared-intelligence-api.md`, `docs/protocol/tools.md`,
  `docs/development/testing.md`.
- **Exit criteria:** `cargo check --workspace --all-targets --locked` and
  `cargo fmt --check` pass; crate boundaries contain no MCP types in the domain
  layer; generated tool input/output schemas are asserted in tests.
- **Next:** Agent — create the three-crate workspace, manifests, models, traits,
  error taxonomy and test skeleton. Operator — authorize implementation.

### R-02 — Phase 2: minimal MCP server

- [ ] **Status:** Proposed (P0), depends on R-01.
- **Outcome:** working stdio MCP server with `strudel_lookup` and
  `strudel_inspect`, structured errors, and both lifecycle modes.
- **Depends on:** local Atlas path dependency and embedded generated dataset;
  published tree-sitter crates; AGPL notices in this repository.
- **Owner of detail:** `docs/protocol/tools.md`,
  `docs/architecture/overview.md` §7, `docs/integrations/strudel-atlas.md`,
  `docs/integrations/tree-sitter.md`.
- **Exit criteria:** `cargo build --locked`, `cargo test`, `cargo clippy -- -D
  warnings`, `cargo fmt --check` pass; `server/discover` and legacy `initialize`
  work over stdio; stdout carries only JSON-RPC; real OpenCode discovery is
  verified; protocol tests are distinguished from stdio integration tests.
- **Next:** Agent — implement adapters, tools and protocol tests. Operator —
  verify OpenCode discovery and decide on the optional wizard (R-08).

### R-03 — Phase 3: language intelligence

- [ ] **Status:** Proposed (P1), depends on R-02.
- **Outcome:** `strudel_validate`, `strudel_diagnostics` and `strudel_explain`
  through the LSP subprocess; `strudel_format` through the Node bridge.
- **Owner of detail:** `docs/integrations/strudel-lsp.md`,
  `docs/integrations/formatter.md`, `docs/integrations/mini-notation.md`.
- **Exit criteria:** real integration tests use the pinned npm binaries and
  sibling fixtures; `BackendUnavailable` is returned cleanly without Node;
  no formatting or semantic rules are reimplemented in Rust.
- **Next:** Operator — approve npm installation and accept the Node 24/26
  runtime dependency. Agent — implement adapters and fixtures.

## Blocked / awaiting operator

- [ ] **R-04 — Phase 4: Atlas resources (P1).** Blocked only on R-02/R-03
  sequencing; source attribution is already resolved upstream. Owner of detail:
  `docs/protocol/tools.md`.
- [ ] **R-05 — Phase 6: distribution (P0 for release).** Blocked on D-03's
  release choice (publish Atlas or vendor it), D-04 legal review, and AGPL
  notices/source availability in this repository. Owner of detail:
  `docs/architecture/decisions.md`.
- [ ] **R-06 — Phase 5: AI workflow prompts (P2).** Depends on the tool surface
  from R-02–R-04; owner of detail is `AGENTS.md` §5.4.

## Deferred

These are out of scope until reopened by an operator. Their detail stays in the
owning documents so a future decision does not rediscover it.

- [ ] **R-07 — Mini-notation AST tools.** `strudel_parse_mini` and
  `strudel_pattern_structure` need a documented upstream headless adapter. Do
  not write a competing parser. Owner of detail:
  `docs/integrations/mini-notation.md`.
- [ ] **R-08 — Interactive OpenCode compatibility wizard.** Opt-in only, asked
  after R-02; never added to `check`, `verify` or CI without explicit approval.
  Owner of detail: `docs/development/testing.md`.
- [ ] **R-09 — Advanced integrations (Phase 7).** Neovim live context, runtime
  integration and musical-intent analysis. Not on the critical path.

## Completed

| Item | Closed | Record |
| --- | --- | --- |
| Phase 0 — Ecosystem investigation | 2026-12-21 | [`docs/archive/ROADMAP-2026-12-21.md`](docs/archive/ROADMAP-2026-12-21.md) |

## Guiding constraints

- `strudel-mcp` is AGPL-3.0-only; preserve upstream notices and attribution.
- No dependency installation, sudo, deletion, Git mutation or first-time
  execution of untrusted binaries without explicit per-command approval.
- No arbitrary code execution from Strudel source; parsing and inspection only.
- No network calls from tools; no diagnostics on MCP stdout.
- Prefer reuse of Atlas, tree-sitter, LSP and formatter over reimplementation.
