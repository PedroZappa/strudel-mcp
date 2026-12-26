# A1 implementation plan — opt-in muted runtime evaluation

**Owner:** this document owns the phased implementation of accepted ADR D-12
and `strdl-nvim` ADR-0083 (options 1A + 2A + 3A). It is a plan, not an
implementation record; each phase has explicit dependencies and exit criteria.
See [`TIER4_DESIGN.md`](TIER4_DESIGN.md) for the architecture and evidence.

## Phase 0 — Security design gate (BLOCKED: 2026-12-26 review findings)

Security review blocked Phase 0 on five high-severity gaps (F-1..F-5); see
[`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md). Phase 1 must not
begin until the operator approves the revised isolated-process design and
the two ADRs are amended.

Tasks:
- Write the threat model for a loopback JSON-lines evaluation listener with
  token auth, covering untrusted JS, file/env exfiltration, network egress,
  resource exhaustion, CDP/flag abuse, stdout hygiene and cross-session
  leakage.
- Pin the wire envelope: request `source`, `max_events`, `max_ms`, `token`;
  response `events`, `cycle_duration`, `truncated`, `runtime_version`,
  `evaluated: true`, `audible: false`, `network_samples_blocked`.
- Pin network-map detection: static detection of `http(s)://`, `strudel.json`
  and shortcut sample-map URLs before evaluation; blocked by default (3A).
- Run a security review of the design before any listener is written.

Exit criteria: operator and security review accept the threat model, envelope
and detection rules; no listener code exists yet.

## Phase 1 — `strdl-nvim` helper opt-in muted endpoint

Depends on: Phase 0.

Tasks:
- Add `editor.mcp.runtime_eval` (default `enable = false`, `endpoint = false`,
  `grant_ttl_ms = 300000`, `max_events = 200`, `max_ms = 2000`) with config
  validation and `:checkhealth strdl` status (never prints the token).
- Add `:StrdlGrantMcpEval` / `:StrdlRevokeMcpEval` commands and Lua API;
  generate a random session-scoped token with idle TTL; revoke on disable,
  session end and `VimLeavePre`.
- Add a loopback-only JSON-lines listener on the existing hidden helper, bound
  to `127.0.0.1` ephemeral port with token auth and ADR-0071 flag policy;
  reject CDP flags and sandbox-weakening flags; never start audio or touch
  audio consent.
- Route requests through the existing muted evaluation path with strict
  bounds, network-map refusal (3A), cancellation and explicit structured
  errors; never return silent empty results.
- Document in `doc/strdl.txt`, `docs/PLUGIN_SKELETON.md`,
  `docs/MCP_CONTEXT_MANUAL.md` and ADR-0083 verification notes; add
  deterministic specs with a fake listener/evaluator.

Exit criteria: `NO_COLOR=1 make verify` green; real helper opt-in test shows
muted-only evaluation, no audio start, no CDP listener and revocation.

## Phase 2 — `strudel-mcp` runtime client

Depends on: Phase 1.

Tasks:
- Add MCP-independent `PatternRuntime` trait and `UnavailablePatternRuntime`
  fallback in `strudel-core`; no MCP types in the domain layer.
- Add `LoopbackPatternRuntime` configured by `STRUDEL_MCP_RUNTIME_ENDPOINT`
  (1A), sending the grant token obtained from an allow-listed
  `runtime_grant` field in the existing ADR-0082 session context snapshot
  (written only while `:StrdlGrantMcpEval` is active, never logged).
- Add `strudel_pattern_events` tool with explicit schemas, `evaluated: true`,
  `audible: false`, `truncated`, `network_samples_blocked`, runtime version
  provenance and structured errors for consent denied, timeout, invalid
  payload and sandbox failure.
- Add fake-runtime unit/stdio tests (happy path, denied consent, expired
  token, timeout, bound enforcement, network-map block, malformed response).

Exit criteria: `make verify` green; all static tools still work when the
runtime endpoint or grant is absent; no stdout pollution.

## Phase 3 — Integration, security review and distribution

Depends on: Phase 2.

Tasks:
- Opt-in real end-to-end integration check (outside required gates) across
  Neovim → helper → `strudel-mcp` → MCP client.
- Security audit of the implemented listener, token handling and bounds.
- Extend the opt-in manual wizard with consent → muted evaluation →
  revocation cases; update notices, changelogs and release notes.

Exit criteria: audit findings resolved; manual wizard verdicts recorded;
licensing/notice review complete.
