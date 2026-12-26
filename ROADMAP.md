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
- [`docs/development/release.md`](docs/development/release.md) owns the Phase 6
  release plan and its open decisions.
- [`docs/development/GUIDE_DOCS_HANDOFF.md`](docs/development/GUIDE_DOCS_HANDOFF.md)
  owns the Phase 2 Atlas guide-docs integration tasks and exit criteria.
- [`../PLAN_GUIDE_DOCS.md`](../PLAN_GUIDE_DOCS.md) owns the cross-project guide
  docs dependency order and Phase 0 operator decisions.
- [`docs/archive/ROADMAP-2026-12-21.md`](docs/archive/ROADMAP-2026-12-21.md),
  [`docs/archive/PHASE-1-2026-12-21.md`](docs/archive/PHASE-1-2026-12-21.md) and
  [`docs/archive/PHASE-2-2026-12-21.md`](docs/archive/PHASE-2-2026-12-21.md),
  [`docs/archive/PHASE-3-2026-12-21.md`](docs/archive/PHASE-3-2026-12-21.md),
  [`docs/archive/PHASE-4-2026-12-21.md`](docs/archive/PHASE-4-2026-12-21.md),
  [`docs/archive/PHASE-5-2026-12-21.md`](docs/archive/PHASE-5-2026-12-21.md) and
  [`docs/archive/R-08-2026-12-21.md`](docs/archive/R-08-2026-12-21.md) hold the
  completed Phase 0–5 and wizard records. Nothing in them is reopened here.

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

Phases 0–5 are closed. The stdio server exposes six tools, a bounded Atlas
resource namespace and six tool-grounded prompts. Atlas, tree-sitter, the pinned
LSP and the pinned formatter are all exercised by real integration tests.
`strudel://atlas/entities/{id}` already serves full Atlas entity JSON, so the
guide-docs work needs no new MCP tool. No active implementation item remains.

## Active work

No active implementation items. Phase 6 is blocked on counsel review and
publication approval; the cross-project guide-docs phase is blocked upstream.

## Blocked / awaiting operator

- [ ] **R-05 — Phase 6: distribution (P0 for release).** `strudel-atlas 0.1.0`
  is pinned from crates.io, a clean-checkout `make check` passes, `0.1.0`
  notes/changelog are staged for a GitHub release of `dist/`, D-10 chose the
  public repository as the AGPL source offer, 0.1.0 is Linux x64 only, and the
  `2.2.1`/`1.8.0`/`0.2.0` upgrade leaves no AGPL-3.0-only package in the
  dependency graph. Remaining gates: counsel review of AGPL §13 and
  source-offer adequacy (D-04/D-10), plus explicit approval to commit, tag
  `v0.1.0` and publish. Owner of detail:
  `docs/architecture/decisions.md` and `docs/development/release.md`.
- [ ] **R-10 — Expose Atlas 0.2.0 guide docs (P1, Phase 2 of guide-docs plan).**
  Blocked on the parent plan's Phase 0 decisions (page scope and distribution
  route) and the published `strudel-atlas 0.2.0` crate (only `0.1.0` exists on
  crates.io). Once unblocked: bump the Atlas pin, derive `dataset_version` from
  the manifest, add the `guides` domain mapping for `Tutorial`/`Recipe`/
  `Technique`/`Workflow`/`Concept`, cover guide lookup and entity resource
  reads in stdio tests, and update integration docs and `CHANGELOG.md`. Owner
  of detail: `docs/development/GUIDE_DOCS_HANDOFF.md` and
  `../PLAN_GUIDE_DOCS.md`.

## Deferred

These are out of scope until reopened by an operator. Their detail stays in the
owning documents so a future decision does not rediscover it.

- [ ] **R-07 — Mini-notation AST tools.** `strudel_parse_mini` and
  `strudel_pattern_structure` need a documented upstream headless adapter. Do
  not write a competing parser. Owner of detail:
  `docs/integrations/mini-notation.md`.
- [ ] **R-09 — Advanced integrations (Phase 7).** Neovim live context, runtime
  integration and musical-intent analysis. Not on the critical path.

## Completed

| Item | Closed | Record |
| --- | --- | --- |
| Phase 0 — Ecosystem investigation | 2026-12-21 | [`docs/archive/ROADMAP-2026-12-21.md`](docs/archive/ROADMAP-2026-12-21.md) |
| R-01 / Phase 1 — Workspace and contracts | 2026-12-21 | [`docs/archive/PHASE-1-2026-12-21.md`](docs/archive/PHASE-1-2026-12-21.md) |
| R-02 / Phase 2 — Minimal MCP server | 2026-12-21 | [`docs/archive/PHASE-2-2026-12-21.md`](docs/archive/PHASE-2-2026-12-21.md) |
| R-08 — OpenCode compatibility wizard | 2026-12-21 | [`docs/archive/R-08-2026-12-21.md`](docs/archive/R-08-2026-12-21.md) |
| R-03 / Phase 3 — Language intelligence | 2026-12-21 | [`docs/archive/PHASE-3-2026-12-21.md`](docs/archive/PHASE-3-2026-12-21.md) |
| R-04 / Phase 4 — Atlas resources | 2026-12-21 | [`docs/archive/PHASE-4-2026-12-21.md`](docs/archive/PHASE-4-2026-12-21.md) |
| R-06 / Phase 5 — AI workflows | 2026-12-21 | [`docs/archive/PHASE-5-2026-12-21.md`](docs/archive/PHASE-5-2026-12-21.md) |

## Guiding constraints

- `strudel-mcp` is AGPL-3.0-or-later; preserve upstream notices and attribution.
- No dependency installation, sudo, deletion, Git mutation or first-time
  execution of untrusted binaries without explicit per-command approval.
- No arbitrary code execution from Strudel source; parsing and inspection only.
- No network calls from tools; no diagnostics on MCP stdout.
- Prefer reuse of Atlas, tree-sitter, LSP and formatter over reimplementation.
