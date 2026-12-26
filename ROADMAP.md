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
- [`docs/development/LIVE_CODING_PLAN.md`](docs/development/LIVE_CODING_PLAN.md)
  owns the Tier 1–4 live-coding expansion, boundaries and exit criteria.
- [`docs/development/TIER4_DESIGN.md`](docs/development/TIER4_DESIGN.md)
  owns the Tier 4 runtime-isolation and semantic-mini design and decisions.
- [`docs/development/RUNTIME_A1_PLAN.md`](docs/development/RUNTIME_A1_PLAN.md)
  owns the phased A1 muted runtime implementation plan.
- [`docs/archive/R-14-B2-2026-12-26.md`](docs/archive/R-14-B2-2026-12-26.md)
  holds the completed Tier 4 B2 static-enrichment record.
- [`docs/development/GUIDE_DOCS_HANDOFF.md`](docs/development/GUIDE_DOCS_HANDOFF.md)
  owns the Phase 2 Atlas guide-docs integration tasks and exit criteria.
- [`../PLAN_GUIDE_DOCS.md`](../PLAN_GUIDE_DOCS.md) owns the cross-project guide
  docs dependency order and Phase 0 operator decisions.
- [`docs/archive/PHASE-6-2026-12-26.md`](docs/archive/PHASE-6-2026-12-26.md)
  holds the completed Phase 6 release record.
- [`docs/archive/R-10-2026-12-26.md`](docs/archive/R-10-2026-12-26.md)
  holds the completed R-10 guide-docs closeout.
- [`docs/archive/R-11-2026-12-26.md`](docs/archive/R-11-2026-12-26.md)
  holds the completed R-11 Tier 1 closeout.
- [`docs/archive/R-12-2026-12-26.md`](docs/archive/R-12-2026-12-26.md)
  holds the completed R-12 Tier 2 closeout.
- [`docs/archive/R-13-2026-12-26.md`](docs/archive/R-13-2026-12-26.md)
  holds the completed R-13 Tier 3 closeout.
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

Phases 0–6 and R-10–R-13 are closed. `v0.1.0` is released on GitHub with the
Linux x64 binary archive; `main` since upgraded to `strudel-atlas =0.2.0` with
official website guides and completed Tier 1. Development of Tiers 2–3 is on
branch `dev`. The stdio server exposes thirteen tools, a bounded Atlas
resource namespace, three opt-in session context resources and nine
tool-grounded prompts. Atlas, tree-sitter, the pinned LSP and the pinned
formatter are all exercised by real integration tests.

## Active work

No active implementation items on `dev`. Tier 3–4 are deferred pending
operator authorization.

## Blocked / awaiting operator

No items currently blocked in this repository.

## Deferred

These are out of scope until reopened by an operator. Their detail stays in the
owning documents so a future decision does not rediscover it.

- [ ] **R-07 — Semantic mini-notation AST.** Syntax-only mini CST tools are in
  R-11; semantic timing/evaluation still needs a documented upstream headless
  adapter. Do not write a competing parser. Owner of detail:
  `docs/integrations/mini-notation.md` and
  `docs/development/LIVE_CODING_PLAN.md`.
- [ ] **R-09 — Advanced integrations (Phase 7).** Neovim live context, runtime
  integration and musical-intent analysis. Superseded by R-13/R-14 for the
  live-coding plan; not on the critical path.
- [ ] **R-14 — Tier 4 remaining: upstream headless mini adapter (B1) and
  any isolated runtime (4A).** B2 static provenance-tagged enrichment is done;
  A4 (runtime stays in `strdl-nvim`) is accepted; B1 upstream design
  discussion is authorized. Any runtime endpoint requires ADR D-12 and a
  threat model. Owner of detail: `docs/development/TIER4_DESIGN.md`,
  `docs/development/LIVE_CODING_PLAN.md` and `AGENTS.md` §9.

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
| R-05 / Phase 6 — distribution | 2026-12-26 | [`docs/archive/PHASE-6-2026-12-26.md`](docs/archive/PHASE-6-2026-12-26.md) |
| R-10 — Atlas 0.2.0 guide docs | 2026-12-26 | [`docs/archive/R-10-2026-12-26.md`](docs/archive/R-10-2026-12-26.md) |
| R-11 — Tier 1 live-coding completeness | 2026-12-26 | [`docs/archive/R-11-2026-12-26.md`](docs/archive/R-11-2026-12-26.md) |
| R-12 — Tier 2 LSP-backed tools | 2026-12-26 | [`docs/archive/R-12-2026-12-26.md`](docs/archive/R-12-2026-12-26.md) |
| R-13 — Tier 3 live context bridge | 2026-12-26 | [`docs/archive/R-13-2026-12-26.md`](docs/archive/R-13-2026-12-26.md) |

## Guiding constraints

- `strudel-mcp` is AGPL-3.0-or-later; preserve upstream notices and attribution.
- No dependency installation, sudo, deletion, Git mutation or first-time
  execution of untrusted binaries without explicit per-command approval.
- No arbitrary code execution from Strudel source; parsing and inspection only.
- No network calls from tools; no diagnostics on MCP stdout.
- Prefer reuse of Atlas, tree-sitter, LSP and formatter over reimplementation.
- Enforced live-coding boundaries: no arbitrary code execution or runtime
  network calls; no duplicated parser/semantic engine/docs database/formatter;
  MCP-specific types stay out of `strudel-core`; Neovim keeps its LSP for
  editor language features while MCP serves AI clients and opt-in docs.
  See `docs/development/LIVE_CODING_PLAN.md`.
