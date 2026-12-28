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

Phases 0–6 and R-10–R-13 are closed. `v0.1.0` is released on GitHub with the
Linux x64 binary archive; `main` since upgraded to `strudel-atlas =0.2.0` with
official website guides and completed Tier 1. Development of Tiers 2–4 A1 is
on branch `dev`. The stdio server exposes fourteen tools, a bounded Atlas
resource namespace, three opt-in session context resources and nine
tool-grounded prompts. Atlas, tree-sitter, the pinned LSP and the pinned
formatter are all exercised by real integration tests.

## Active work

Opened 2026-12-28 from a cross-project status review. This section
supersedes the earlier statement that no items are active on `dev`. Tiers 1
and 2 are implemented, and Tier 3 (MCP side) is recorded as implemented.
Tier 4 A1 phases 0–3 are recorded as verified on 2026-12-27 and all five
manual wizard cases passed on 2026-12-28. Items R-16 to R-20 below are the
remaining work.

- [ ] **R-16 (P0): close A1 operator verification.** Status: Blocked on
  explicit operator acceptance of the A1 residual risks.
  - Problem: Phase 3 of `RUNTIME_A1_PLAN.md` requires manual wizard verdicts
    recorded by an operator. The plan also records a known limitation: the
    muted browser loads the operator page rather than a minimal entrypoint.
  - Outcome: operator verdicts from `make mcp-runtime-manual` in `strdl-nvim`
    (5 cases, tracked as `strdl-nvim` R-139), and an explicit operator
    acceptance of the residual risks in
    [`RUNTIME_A1_THREAT_MODEL.md`](docs/development/RUNTIME_A1_THREAT_MODEL.md).
  - Verdicts recorded 2026-12-28 in
    `../strdl-nvim/tests/fixtures/mcp-runtime-manual/results/`: **5/5 passed**
    (R001 `p` 09:15/09:48 after two earlier `f`; R002 `p` 09:52; R003 `p` 10:09
    after one `f`; R004 `p` 10:11; R005 `p` 10:18), also recorded in
    `../strdl-nvim/docs/adr/0083-opt-in-muted-runtime-evaluation-endpoint.md`.
    A later 11:08 `f` on R001 was a timing race in `strdl-nvim`'s
    `late blocked egress is attributed to the next evaluation` spec; patched at
    11:09:59 UTC and baseline green again (463/463 and 23/23). `--resume`
    reports "no case matches" because all five case ids already have `p`
    records across the accumulated result logs (and the Makefile menu already
    appends `--run`). The F-1 residual-risk wording in
    [`RUNTIME_A1_PLAN.md`](docs/development/RUNTIME_A1_PLAN.md) was corrected
    to state that the REPL compiles `source` as arbitrary JavaScript.
  - Operator decision (2026-12-28): **independent security re-review first**
    before residual-risk acceptance; matches the recommendation in
    `../strdl-nvim` R-139 and ADR-0083. That review completed 2026-12-28:
    no confirmed token leak, audio bypass or external egress bypass, and no
    High/Critical issue; two Medium release-blocking findings remain in
    `strdl-nvim` — F-A1 (millisecond instead of second rate windows, ~1000×
    cap bypass) and F-A2 (expired grant not rotated; renewal hits
    `EADDRINUSE`). Full record in
    [`RUNTIME_A1_PLAN.md`](docs/development/RUNTIME_A1_PLAN.md). F-A3 (Rust
    default grant path) and D-12 wording drift are fixed in this repository.
  - F-A1/F-A2 remediation (operator-authorized 2026-12-28): `strdl-nvim` now
    uses a second-granularity 10 requests/s cap before `readGrant` and revokes
    expired grants before renewal (plus listener self-close on
    `token_expired`), with deterministic specs; `strdl-nvim`
    `NO_COLOR=1 make verify` green (8/8 Lua specs, 460/460 helper checks).
  - H-1/H-2 mitigation (2026-12-28): `strdl-nvim` stubs
    `speechSynthesis.speak` in `MUTED_PAGE_INIT` and adds `--no-proxy-server`
    to the launch allowlist, with deterministic specs; `NO_COLOR=1 make verify`
    green (461/461 helper checks, 8/8 Lua specs, JS types, Markdown width).
    Live TTS-audio and active proxy/WebRTC probing remain unverified.
  - Remaining: explicit operator residual-risk acceptance in
    `RUNTIME_A1_THREAT_MODEL.md` with name and date.
  - Exit criteria: verdicts are recorded by the operator (done). The agent
    updates the plan with the verdict references (done). The independent
    security re-review is recorded and F-A1/F-A2 fixed (done). Residual-risk
    acceptance recorded with name and date (outstanding).
- [ ] **R-17 (P0): decide the `dev` → `main` merge and the next release.**
  Status: In progress — operator decided to merge `dev` into `main` and target
  `v0.2.0` (2026-12-28); no Git mutation is authorized yet.
  - Problem: `dev` has 10 commits that `main` lacks, covering Tier 2, Tier 3
    and the Tier 4 A1 work. `main` (`00d0d02`) is an ancestor of `dev`, so the
    merge is a fast-forward; only `v0.1.0` is tagged.
  - Outcome: an approved merge and a `0.2.0` release.
  - Preparation done: workspace version bumped to `0.2.0` (`Cargo.toml`,
    `Cargo.lock`); `docs/development/release-notes-template.md` drafted;
    `docs/development/release.md` records the pending next-release gates;
    `NO_COLOR=1 make verify` green (90 tests, release binary built).
  - Exit criteria: R-16 independent security re-review and residual-risk
    acceptance, legal review under D-04/D-10, and the operator's separate
    explicit approval for each Git command (merge, commit, tag, push). This
    plan does not run any merge without that approval.
- [ ] **R-18 (P1): verify the Tier 3 live context bridge end to end.** Status:
  Proposed.
  - Problem: D-11 chose a bounded snapshot file read from
    `STRUDEL_MCP_CONTEXT_FILE`. The MCP side is recorded as implemented on
    2026-12-26. The `strdl-nvim` writer (ADR-0082, Accepted) was not located in
    `lua/` during the 2026-12-28 review, which is tracked as `strdl-nvim` R-140.
  - Outcome: a verified path from writer to MCP resource, default-off, with
    bounded payloads.
  - Exit criteria: the agent adds or confirms tests for missing and stale files,
    oversize payloads and the disabled default. The operator records verdicts
    from `make mcp-context-manual`.
- [ ] **R-19 (P1): verify real MCP client compatibility.** Status: Proposed.
  - Problem: `AGENTS.md` §8 requires testing actual client behaviour, not only
    protocol compliance. [`OPENCODE_MANUAL.md`](docs/development/OPENCODE_MANUAL.md)
    defines the procedure, but I found no recorded OpenCode result for the
    current 14-tool build.
  - Outcome: a recorded OpenCode result, plus a second MCP client or a
    documented reason for not testing one.
  - Exit criteria: the operator runs the OpenCode manual and records verdicts.
    The agent records the result and any client-specific limitation.
- [ ] **R-20 (P1): measure startup and request latency.** Status: Proposed.
  - Problem: [`testing.md`](docs/development/testing.md) requires startup,
    discovery, lookup, parse and memory measurements with p50/p95/p99. The only
    recorded latency figure I found is the formatter bridge's P95 (about
    619 ms, in [`formatter.md`](docs/integrations/formatter.md)). No baseline
    covers the other paths.
  - Outcome: a reproducible baseline for each measured path, recorded before
    any budget is set.
  - Exit criteria: the agent defines a harness outside `make check` and
    `make verify`, and records results in `testing.md`. The operator approves
    any budget.
## Blocked / awaiting operator

- **R-16** — wizard verdicts (5/5), independent security re-review and
  F-A1/F-A2 fixes are recorded; awaits explicit operator residual-risk
  acceptance with name and date.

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
- [ ] **R-14 — Tier 4 remaining: upstream headless mini adapter (B1) and any
  separate isolated runtime (4A).** B2 static provenance-tagged enrichment is
  done; A4 (runtime stays in `strdl-nvim`) is accepted with the narrow D-12
  exception for the opt-in muted A1 endpoint, whose phases 0–3 and 5/5 manual
  wizard cases are verified, with an independent security re-review pending
  before residual-risk acceptance (R-16). B1 upstream design discussion is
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
| R-21 — Atlas pin provenance | 2026-12-28 | [`docs/archive/R-21-2026-12-28.md`](docs/archive/R-21-2026-12-28.md) |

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
