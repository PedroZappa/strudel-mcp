# Tier 4 design — isolated runtime and semantic mini analysis (R-14)

**Status:** operator decisions recorded 2026-12-26: **B2 implemented**
(static provenance-tagged enrichment), **A4 accepted** (runtime stays in
`strdl-nvim`), **B1 design discussion authorized** (no code changes upstream
without that project's approval), and **A1 design accepted** in D-12 /
`strdl-nvim` ADR-0083 with options 1A + 2A + 3A (muted read-only endpoint).
This document owns the Tier 4 architecture options, evidence, recommendation
and gates; [`ROADMAP.md`](../../ROADMAP.md) links here and
[`RUNTIME_A1_PLAN.md`](RUNTIME_A1_PLAN.md) owns the phased A1 implementation.
It builds on the enforced boundaries in
[`LIVE_CODING_PLAN.md`](LIVE_CODING_PLAN.md).

## Problem and evidence

Live-coding agents need two capabilities that are deliberately absent today:

1. **Runtime-grounded answers** — actual events, haps, cycle duration, played
   sample names, or audible verification of a pattern.
2. **Semantic mini-notation answers** — pitch, sample identity, timing and
   event relationships, beyond the syntax-only CST delivered in R-11.

Authoritative constraints from the ecosystem:

- `AGENTS.md` §9: no arbitrary shell execution or implicit execution of
  user-supplied code; if runtime evaluation is ever considered, it must be a
  **separate subsystem** with explicit isolation and security requirements.
  Parsing or validating code never makes it safe to execute.
- `strudel-lsp-server` `docs/DECISIONS.md` ADR-111, ADR-112, ADR-113 and
  ADR-117 rejected an evaluable mini-notation AST, numeric constant folding,
  dynamic/spread sample-key inference and mini step semantic tokens. The
  reasons are soundness: sound inventories are mutable runtime state
  (`samples({...})`, aliases, remote maps, `registerSound`), no closed-world
  catalog exists, and no local value model can resolve arbitrary JS
  expressions. ADR-006 excludes a general JS evaluator as a standing non-goal.
- `strdl-nvim` already implements an isolated runtime helper (hidden Node +
  Chromium, `strdl/1` JSON-lines envelopes, explicit audio consent, ADR-0008,
  ADR-0012, ADR-0071 rejecting CDP listeners and sandbox-weakening flags).
  That is the only existing authoritative Strudel evaluator in this ecosystem.
- `strudel-mcp` currently exposes 14 tools (13 static-analysis tools plus the
  opt-in `strudel_pattern_events` runtime client), 12 Atlas domains + `guides`,
  3 opt-in session context resources and 9 prompts; see
  [`../protocol/tools.md`](../protocol/tools.md). Its `MiniNotationParser` trait
  slot in `strudel-core` remains reserved.

## Two separable subproblems

- **4A — Isolated runtime:** "What does this pattern actually play?" No
  static solution; requires executing user JavaScript.
- **4B — Semantic mini analysis:** "What do these mini steps mean musically?"
  Only partially, with provenance-tagged static facts.

Do not conflate them. Solving 4B by quietly executing JavaScript would violate
the §9 boundary; solving 4A inside the MCP process would violate isolation.

## 4A — Isolated runtime options

- **A1 — Reuse `strdl-nvim`'s runtime helper.** Opt-in, narrow read-only
  evaluation endpoint on the existing hidden Node/Chromium helper via a local
  bridge. *Pros:* reuses the authoritative evaluator and proven ADR-0071
  isolation; no duplicated runtime. *Cons:* couples MCP to the Neovim helper
  lifecycle; needs a new `strdl-nvim` ADR and strict capability gating.
- **A2 — Dedicated `strudel-mcp` runtime sidecar.** Separate opt-in
  Node/Chromium process with a narrow stdio protocol. *Pros:* independent of
  Neovim. *Cons:* extra process, packaging and consent surface; duplicates
  ADR-0071 policy work.
- **A3 — Per-request isolated evaluator.** Fresh short-lived sandbox per
  query. *Pros:* strongest per-call isolation. *Cons:* startup latency is
  unusable for live coding; still needs sandbox policy.
- **A4 — Keep runtime in `strdl-nvim` only.** MCP stays static; agents use
  session context and editor-side playback. *Pros:* zero new execution surface
  in MCP. *Cons:* agents cannot directly verify audible output or events.

**Mandatory security requirements for any 4A option** (all must hold before
implementation is considered):

- Default-off opt-in plus an explicit per-session execution grant, separate
  from MCP connection.
- No shell execution; no arbitrary Chromium/Node flags; reject CDP listeners
  and sandbox-weakening flags (align with `strdl-nvim` ADR-0071).
- Stdio or loopback-only local transport with bounded message sizes, source
  size, evaluation time, memory and retained event history.
- No environment variables, credentials or arbitrary filesystem reads exposed
  to evaluated code; explicit policy for network sample maps.
- Clean MCP stdout (JSON-RPC only), structured errors, auditable AGPL and
  Chromium notices.

## 4B — Semantic mini-notation options

- **B1 — Upstream headless mini adapter.** Contribute a documented headless
  adapter to `strudel-lsp-server` (or `@strudel/mini`) exposing authoritative
  token/AST/semantic facts, then consume it. *Pros:* single authoritative
  parser and catalog; respects ADR-111/113 soundness gates. *Cons:*
  cross-project work and upstream ADR; no guaranteed timeline.
- **B2 — Provenance-tagged static enrichment.** Combine the existing
  `mini_pattern` CST (R-11), Atlas `mini_notation_operator` entities, bounded
  guide examples and literal-key catalog facts, with explicit non-goals.
  *Pros:* no new parser, runtime or dependency; sound today. *Cons:* cannot
  claim pitch, timing, dynamic sample identity or event order.
- **B3 — Local mini evaluator in Rust.** *Rejected:* competing
  parser/evaluator, violates the reuse policy and upstream soundness gates.

## Recommendation

1. **Start with B2 (static enrichment, P2).** Add a provenance-tagged
   mini-notation enrichment tool or extend `strudel_pattern_structure` with
   operator documentation IDs from Atlas, literal sample/note references where
   a pinned catalog supports them, and an explicit `semantic_limits` field
   stating what is *not* inferred (pitch, timing, dynamic sample keys, event
   order). No code execution, no new dependency, no competing parser.
2. **Pursue B1 as an upstream collaboration track.** Propose a documented
   headless mini adapter in `strudel-lsp-server` backed by its pinned
   `@strudel/mini` grammar and versioned catalog; consume only after it is
   published and ADR-reviewed.
3. **Gate 4A behind a separate ADR (D-12) and operator approval.** Recommend
   **A4 for now** (runtime stays in `strdl-nvim`), and revisit **A1** only if a
   narrow, opt-in, read-only evaluation endpoint can be added to the existing
   helper without weakening its isolation posture. A2/A3 are not recommended.

## Implemented (B2, 2026-12-26)

`strudel_pattern_structure` accepts `include_docs` and returns
`semantic_limits` plus provenance-tagged `operator_docs` resolved from Atlas
`mini_notation_operator` records via a static CST-node cross-reference. No
code execution, no new dependency, no competing parser. See
[`../archive/R-14-B2-2026-12-26.md`](../archive/R-14-B2-2026-12-26.md).

## Exit criteria (remaining)

- **B1:** upstream adapter documented and released; MCP consumes it behind a
  trait with real integration and error-path tests. Design discussion
  authorized; no upstream code changes without that project's approval.
- **4A:** ADR D-12 accepted with threat model, consent flow, resource bounds,
  isolation verification and licensing review before any evaluator is wired.
  A4 remains the accepted posture until then. Draft D-12 in
  [`../architecture/decisions.md`](../architecture/decisions.md) and the
  proposed companion `strdl-nvim` ADR-0083 are written for operator review;
  neither authorizes implementation.

## Open decisions for the operator

1. Approve **B2** implementation as the first Tier 4 step?
2. Approve **A4** (keep runtime in Neovim) and defer any MCP runtime endpoint
   until an A1 design and threat model are reviewed?
3. Authorize approaching `strudel-lsp-server` about B1 (design discussion
   only; no code changes to that project without its own approval)?
