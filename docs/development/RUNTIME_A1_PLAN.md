# A1 implementation plan — opt-in muted runtime evaluation

**Owner:** this document owns the phased implementation of accepted ADR D-12
and `strdl-nvim` ADR-0083 (options 1A + 2A + 3A). It is a plan, not an
implementation record; each phase has explicit dependencies and exit criteria.
See [`TIER4_DESIGN.md`](TIER4_DESIGN.md) for the architecture and evidence.

**Update 2026-12-29 (`strdl.nvim` ADR-0087 / R-143):** the operator accepted
Option 2 (dedicated minimal muted HTML entrypoint with an asset allowlist).
`strdl.nvim` implemented `/muted.html` and `/muted-entrypoint.mjs`; the residual
risk entry in [`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md) was
amended accordingly. Re-running `make mcp-runtime-manual` (5 cases) and an
independent security re-review are release gates before publication.

## Phase 0 — Security design gate (revised 2026-12-26)

Security review blocked the initial A1 draft on five high-severity gaps
(F-1..F-5); see [`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md).
The operator approved the revised dedicated-process design, raw TCP NDJSON
framing (N-1) and same-UID out-of-scope residual risk with protocol hardening
(N-2); both ADRs and [`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md)
were reconciled to N-1..N-6. Phase 0 exit requires a clean security re-review.

Tasks:
- Threat model for a dedicated muted Chromium process with loopback
  token-authenticated listener, treating evaluated JS as hostile.
- Pin the wire envelope: raw TCP NDJSON at `127.0.0.1:<port>`, request
  `source`, `max_events`, `max_ms`, `token`, `generation`; response `events`,
  `cycle_duration`, `truncated`, `runtime_version`, `evaluated: true`,
  `audible: false`, `network_samples_blocked`, plus numeric listener caps.
- Pin browser-enforced egress denial as the security control; static
  network-map detection (3A) is only a coarse prefilter.
- Pin dedicated grant storage (≤ 60 s absolute TTL, `fstat` on fd,
  synchronous atomic revoke, socket rotation + generation epoch), exact muted
  flag/env allowlist, process-group kill and respawn backoff.

Exit criteria: reconciled design passes security re-review with no unresolved
high risk; no listener code exists yet.

## Phase 1 — `strdl-nvim` helper opt-in muted endpoint

Depends on: Phase 0.

Tasks:
- Add `editor.mcp.runtime_eval` (default `enable = false`, `endpoint = false`,
  `grant_ttl_ms = 60000`, `max_events = 200`, `max_ms = 2000`) with config
  validation and `:checkhealth strdl` status (never prints the token).
- Add `:StrdlGrantMcpEval` / `:StrdlRevokeMcpEval` commands and Lua API;
  generate a random 256-bit session-scoped token with ≤ 60 s absolute TTL in a
  dedicated `0600` file in a `0700` directory; revoke via unlink + atomic
  clear, socket rotation and generation epoch on disable, `VimLeavePre` and
  explicit revoke.
- Launch a pinned Playwright bundled Chromium process with forced
  `--mute-audio`, strict flag/env allowlist (ignore operator overrides),
  no `exposeFunction` or `addInitScript` Node bridges, pinned JS heap flag
  and two-layer browser + resolver egress denial.
- Add a raw TCP NDJSON listener on `127.0.0.1` ephemeral port with token and
  generation checks, pinned line/connection/idle/rate caps and invalid-token
  backoff; process-group kill + respawn backoff on timeout or revocation.
- Route requests through the dedicated muted evaluation path with strict
  bounds, coarse prefilter (3A), browser-level egress blocking and explicit
  structured errors; never return silent empty results.
- Document in `doc/strdl.txt`, `docs/PLUGIN_SKELETON.md`,
  `docs/MCP_CONTEXT_MANUAL.md` and ADR-0083 verification notes; add
  deterministic specs with a fake listener/evaluator.

Exit criteria (verified 2026-12-27 in `strdl-nvim` commits `31c0fcc`,
`f4978b4`): `NO_COLOR=1 make verify` green (1186 checks, 74/74 specs);
deterministic `tests/helper/mcp-runtime.test.mjs` and
`tests/unit/mcp_runtime_spec.lua` cover grant lifecycle, caps, prefilter,
playback refusal, token/generation checks and revoke; real opt-in listener
smoke with Playwright bundled Chromium 159.0.8154.6 returned muted events for
`s("bd sd")` (`evaluated: true`, `audible: false`, `{"s":"bd"}` / `{"s":"sd"}`)
and clean revoke ack + exit 0. No audible output or CDP listener; N-7 WebRTC
flag and `revoke` ack schema enforced.

## Phase 2 — `strudel-mcp` runtime client

Depends on: Phase 1.

Tasks:
- Add MCP-independent `PatternRuntime` trait and `UnavailablePatternRuntime`
  fallback in `strudel-core`; no MCP types in the domain layer.
- Add `LoopbackPatternRuntime` configured by `STRUDEL_MCP_RUNTIME_ENDPOINT`
  (1A, literal loopback grammar only), reading the grant token from the
  dedicated `0600` grant file with `O_NOFOLLOW`, ownership/mode and absolute
  expiry checks; never log the token or project it into any MCP resource.
- Add `strudel_pattern_events` tool with explicit schemas, `evaluated: true`,
  `audible: false`, `truncated`, `network_samples_blocked`, runtime version
  provenance and structured errors for consent denied, timeout, invalid
  payload and sandbox failure.
- Add fake-runtime unit/stdio tests (happy path, denied consent, expired
  token, timeout, bound enforcement, network-map block, malformed response).

Exit criteria (verified 2026-12-27 on `dev`): `make verify` green (88 tests,
Clippy clean); stdio test discovers all 14 tools and checks
`strudel_pattern_events` returns `backend_unavailable` without a runtime;
`runtime.rs` fake-listener tests cover happy path, explicit error codes,
grant validation and timeouts; real end-to-end check against the `strdl-nvim`
muted listener returned `evaluated: true`, `audible: false`, events
`{"s":"bd"}` / `{"s":"sd"}` for `s("bd sd")`, propagated
`network_samples_blocked`, and completed clean revoke.

## Phase 3 — Integration, security review and distribution

Depends on: Phase 2.

Tasks:
- Opt-in real end-to-end integration check (outside required gates) across
  Neovim → helper → `strudel-mcp` → MCP client: **verified 2026-12-27** with
  `strudel_pattern_events` returning muted events, explicit
  `network_samples_blocked` propagation and clean revoke ack.
- Security audit of the implemented listener, token handling and bounds:
  **completed 2026-12-27**; F-1..F-10 resolved or bounded as follows.
  High: `revoke` authenticates against the still-live grant before clearing it
  and awaits the ack; browser/route/CSP-blocked egress sets
  `network_samples_blocked` and `truncated: true` in the response.
  Medium: generation and absolute expiry rechecked before commit; process-group
  `SIGTERM`→`SIGKILL` with exit confirmation and exponential respawn backoff;
  `O_NOFOLLOW|O_CLOEXEC` + `fstat` uid/mode/size grant checks in both projects;
  `vim.uv.hrtime()`-anchored absolute TTL ≤ 60 s and aligned default grant
  path (`$XDG_RUNTIME_DIR/nvim/strdl-mcp-runtime/grant.json`); strict request
  key allowlists, invalid-token backoff, pre-concat size cap, in-flight idle
  timeout guard and coarse playback prefilter covering `start()` and computed
  bracket forms. Low: strict endpoint grammar, bounded Rust response line,
  required completeness flags, finite/bounded event fields, explicit grant
  clear errors and `0700` dir enforcement. Known limitation: the muted browser
  loads the operator page (with `--mute-audio`, `autostart: false`, CSP and
  post-boot removal of audio globals) rather than a dedicated minimal HTML
  entrypoint. **The Strudel REPL compiles the request's `source` as arbitrary
  JavaScript**, so containment rests wholly on muted Chromium flag/env
  isolation, browser-level egress denial and process kill — not on a
  mini-notation-only input grammar (F-1 in `strdl-nvim` ADR-0083).
- Extend the opt-in manual wizard with consent → muted evaluation →
  revocation cases: **done** in `strdl-nvim` `scripts/mcp-runtime-manual.mjs`
  (`make mcp-runtime-manual`, 5 escalating cases, `docs/MCP_RUNTIME_MANUAL.md`,
  deterministic structural spec `tests/helper/mcp-runtime-manual.test.mjs`;
  `NO_COLOR=1 make verify` green with 1190 checks).
- Licensing/notice review: **no new Rust or npm dependencies** in either
  repository (`Cargo.toml`/`package.json` unchanged); Playwright bundled
  Chromium is installed locally for opt-in verification only, not bundled in
  any distribution. `THIRD_PARTY_NOTICES.md` and `licenses/INDEX.md` need no
  new entries. Human wizard verdicts: **5/5 passed on 2026-12-28** in
  `../strdl-nvim/tests/fixtures/mcp-runtime-manual/results/` (R001–R005), with
  a later R001 failure traced to a timing race in the `strdl-nvim` spec and
  resolved by a spec patch the same day; the F-1 residual-risk wording in
  this plan was corrected to match `strdl-nvim` ADR-0083.

Exit criteria: audit findings resolved (including F-1 wording); manual wizard
verdicts recorded by an operator (5/5); licensing/notice review complete;
**outstanding:** operator chose 2026-12-28 to require an independent security
re-review before accepting the residual risks in
[`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md) (matching
`../strdl-nvim` R-139 / ADR-0083); the acceptance with name and date is still
unrecorded.

## Independent security re-review (2026-12-28)

A fresh read-only `security-auditor` pass over both repositories confirmed
**no token leak, no audio bypass and no external egress bypass**, and verified
the prior F-1 wording, F-2 evaluation-integrity and F-3 listener-framing fixes.
No High/Critical issue remains. Two **Medium** findings are release-blocking
for A1 acceptance until fixed or explicitly accepted by the operator:

- **F-A1 (`strdl-nvim`):** listener rate windows compare `Date.now()`
  (milliseconds) against `10` and `20` caps, yielding 10,000/s post-auth and
  20,000/s pre-auth instead of 10/s and 20/s. Unauthenticated requests hit
  synchronous `readGrant` before token checks. Cross-user loopback DoS on A1.
- **F-A2 (`strdl-nvim`):** an expired grant is not revoked or rotated;
  `:StrdlGrantMcpEval` after TTL hits `EADDRINUSE` on the stale listener,
  fails the new grant and clears its grant file.

Lower-severity findings: **F-A3** (Rust default grant path omitted the `nvim`
component — fixed in `crates/strudel-mcp/src/main.rs` to match
`vim.fn.stdpath('run')` and covered by a unit test), **F-A4** (abandoned
Chromium on launch timeout and Lua SIGKILL stop path), **F-A5** (documentation
drift resolved in this repository's D-12; `strdl-nvim` ADR-0083 still has a
stale F-1 bullet). Unverified hypotheses requiring authorized opt-in tests:
**H-1** (`speechSynthesis.speak` TTS audio path) and **H-2** (OS proxy /
WebRTC-over-TCP egress). Static review only; no JavaScript executed and no
live Chromium listener contacted.

**F-A1/F-A2 remediation (2026-12-28, operator-authorized).** In `strdl-nvim`,
the listener now enforces a single second-granularity 10 requests/s budget
before `readGrant` (F-A1), and `M.grant()` revokes an expired grant before
issuing a new one while the listener closes itself after flushing
`token_expired` (F-A2), with deterministic specs for both. `strdl-nvim`
`NO_COLOR=1 make verify` is green (8/8 Lua muted-runtime specs, 460/460 helper
checks, type check and health report). H-1 (TTS `speechSynthesis.speak`) and
H-2 (OS proxy / WebRTC-over-TCP) were then mitigated by stubbing
`speechSynthesis.speak` in `MUTED_PAGE_INIT` and adding `--no-proxy-server` to
the strict Chromium launch allowlist, with deterministic specs;
`strdl-nvim` `NO_COLOR=1 make verify` remains green (461/461 helper checks,
8/8 Lua specs, JS types, Markdown width, health report). Live TTS-audio and
active proxy/WebRTC probing remain unverified; F-A4 process-leak edge cases
remain Low follow-ups.

**Residual-risk acceptance (2026-12-28):** the operator explicitly accepted
the remaining A1 residual risks recorded in
[`RUNTIME_A1_THREAT_MODEL.md`](RUNTIME_A1_THREAT_MODEL.md) under "Residual-risk
acceptance" (Zedro, 2026-12-28). R-16 is closed; see
[`../archive/R-16-2026-12-28.md`](../archive/R-16-2026-12-28.md).
