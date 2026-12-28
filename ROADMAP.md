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
- [`docs/archive/R-15-2026-12-28.md`](docs/archive/R-15-2026-12-28.md)
  holds the completed stale-document reconciliation record.
- [`docs/archive/R-16-2026-12-28.md`](docs/archive/R-16-2026-12-28.md)
  holds the completed A1 operator verification and residual-risk record.
- [`docs/archive/R-17-2026-12-28.md`](docs/archive/R-17-2026-12-28.md)
  holds the completed `0.2.0` merge and release record.
- [`docs/archive/R-22-2026-12-28.md`](docs/archive/R-22-2026-12-28.md)
  holds the completed server integration doc reconciliation record.
- [`docs/archive/R-24-2026-12-28.md`](docs/archive/R-24-2026-12-28.md)
  holds the completed R-18 writer status reconciliation record.
- [`docs/archive/R-20-2026-12-28.md`](docs/archive/R-20-2026-12-28.md)
  holds the completed latency baseline and advisory-budget record.
- [`docs/archive/R-21-2026-12-28.md`](docs/archive/R-21-2026-12-28.md)
  holds the completed Atlas pin provenance record.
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

Phases 0–6 and R-10–R-17 are closed. `v0.2.0` is released on GitHub with the
Linux x64 binary archive at `2703b8a`, covering `strudel-atlas =0.2.0`,
official website guides, Tier 1–3 and Tier 4 A1; `v0.1.0` remains the earlier
release. The stdio server exposes fourteen tools, a bounded Atlas resource
namespace, three opt-in session context resources and nine tool-grounded
prompts. Atlas, tree-sitter, the pinned LSP and the pinned formatter are all
exercised by real integration tests.

## Active work

Opened 2026-12-28 from a cross-project status review. This section
supersedes the earlier statement that no items are active on `dev`. Tiers 1
and 2 are implemented, and Tier 3 (MCP side) is recorded as implemented.
Tier 4 A1 verification and residual-risk acceptance closed on 2026-12-28
(R-16), `v0.2.0` was released (R-17), and the latency baseline was recorded
with no budget (R-20). Items R-18 and R-19 below are the remaining work.

- [ ] **R-18 (P1): verify the Tier 3 live context bridge end to end.** Status:
  In progress — agent tests confirmed; `C001` passed by the operator, `C002`–`C005` outstanding.
  - Problem: D-11 chose a bounded snapshot file read from
    `STRUDEL_MCP_CONTEXT_FILE`. The MCP side is implemented on 2026-12-26, and
    the `strdl-nvim` writer is present at `../strdl-nvim/lua/strdl/context_writer.lua`
    (ADR-0082, Accepted) with `../strdl-nvim/docs/MCP_CONTEXT_MANUAL.md`
    defining the 5-case `make mcp-context-manual` wizard (`strdl-nvim` R-140).
  - Outcome: a verified path from writer to MCP resource, default-off, with
    bounded payloads.
  - Agent work done: `context.rs` tests confirm missing, stale, unknown-field
    and oversize-excerpt rejection; added
    `disabled_default_provider_reports_explicit_unavailable_error` for the
    default-off provider. `NO_COLOR=1 make verify` green (92 tests). A
    deterministic headless `context_probe.lua` (`mode=write`) →
    `mcp-context-query.mjs` check confirmed the real writer's `0600` snapshot
    (`mode_bits=33152`) is read by the release binary with
    `cursor.utf16_column=2`, `pattern_excerpt`, `uri` and
    `resource=strudel://session/buffer`; `mode=stale` produced the explicit
    `stale (60s old, limit 30s)` error. These are agent checks, not human
    wizard verdicts.
  - Operator verdicts: `C001-deterministic-writer` `p` on 2026-12-28 in
    `../strdl-nvim/tests/fixtures/mcp-context-manual/results/2026-12-28T13-23-47-349Z.jsonl`;
    `C002`–`C005` remain. Resume with `make mcp-context-manual ARGS="--resume"`
    (the menu already appends `--run`).
  - Exit criteria: agent tests (done). The operator records verdicts from
    `make mcp-context-manual` with `STRDL_MCP_CONTEXT_SERVER` set to this
    repository's release binary.
- [ ] **R-19 (P1): verify real MCP client compatibility.** Status: In progress
  — agent client-connection checks passed; operator wizard verdicts outstanding.
  - Problem: `AGENTS.md` §8 requires testing actual client behaviour, not only
    protocol compliance. [`OPENCODE_MANUAL.md`](docs/development/OPENCODE_MANUAL.md)
    defines the procedure, but no recorded OpenCode result exists for the
    current 14-tool build.
  - Outcome: a recorded OpenCode result, plus a second MCP client or a
    documented reason for not testing one.
  - Agent checks (not human verdicts): `opencode v2.6.7` — `opencode mcp list`
    reports `✓ strdl connected` against `target/debug/strudel-mcp`.
    Informational only: a local `claude` CLI health-check in an isolated
    `CLAUDE_CONFIG_DIR` reported `✔ Connected` against the release binary
    (no LLM/API call).
  - Documented reason for not testing a second client (operator, 2026-12-28):
    the operator only has OpenCode configured as an MCP client and cannot test
    Claude Code as a second client. R-19 therefore requires only a recorded
    OpenCode result plus this documented limitation.
  - Exit criteria: the operator runs the OpenCode manual and records verdicts.
    The agent records the result and the documented second-client limitation.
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
- [ ] **R-23 — Coordinate the next server release pin (P2).** Server `main`
  carries narrow `TextEdit` formatting (ADR-196), A-2/A-5 hardening and CI,
  and the Kabelsalat `S` fact (ADR-201), none released yet. When a separate
  server release is authorized, verify the formatter bridge and LSP subprocess
  diagnostics against the new pin and update integration docs. Exit criteria:
  pin bump decision plus passing integration tests.
- [ ] **R-09 — Advanced integrations (Phase 7).** Neovim live context, runtime
  integration and musical-intent analysis. Superseded by R-13/R-14 for the
  live-coding plan; not on the critical path.
- [ ] **R-14 — Tier 4 remaining: upstream headless mini adapter (B1) and any
  separate isolated runtime (4A).** B2 static provenance-tagged enrichment is
  done; A4 (runtime stays in `strdl-nvim`) is accepted with the narrow D-12
  exception for the opt-in muted A1 endpoint, whose phases 0–3, 5/5 manual
  wizard cases, independent re-review, F-A1/F-A2 fixes and operator
  residual-risk acceptance are complete (R-16). B1 upstream design discussion is
  authorized; any additional runtime endpoint requires a new ADR and threat
  model. Owner of detail: `docs/development/TIER4_DESIGN.md`,
  `docs/development/RUNTIME_A1_PLAN.md`,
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
| R-15 — stale planning documents | 2026-12-28 | [`docs/archive/R-15-2026-12-28.md`](docs/archive/R-15-2026-12-28.md) |
| R-16 — A1 operator verification | 2026-12-28 | [`docs/archive/R-16-2026-12-28.md`](docs/archive/R-16-2026-12-28.md) |
| R-17 — `dev` → `main` merge and `0.2.0` | 2026-12-28 | [`docs/archive/R-17-2026-12-28.md`](docs/archive/R-17-2026-12-28.md) |
| R-22 — server integration doc accuracy | 2026-12-28 | [`docs/archive/R-22-2026-12-28.md`](docs/archive/R-22-2026-12-28.md) |
| R-24 — R-18 writer status reconciliation | 2026-12-28 | [`docs/archive/R-24-2026-12-28.md`](docs/archive/R-24-2026-12-28.md) |
| R-21 — Atlas pin provenance | 2026-12-28 | [`docs/archive/R-21-2026-12-28.md`](docs/archive/R-21-2026-12-28.md) |
| R-20 — latency baseline | 2026-12-28 | [`docs/archive/R-20-2026-12-28.md`](docs/archive/R-20-2026-12-28.md) |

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
