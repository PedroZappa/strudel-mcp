# A1 Phase 0 — Threat model, wire envelope and detection rules

**Status:** Phase 0 design artifact for operator and security review; **no
listener or runtime code is authorized by this document alone**. Implements
the Phase 0 gate in [`RUNTIME_A1_PLAN.md`](RUNTIME_A1_PLAN.md) for accepted
D-12 and `strdl-nvim` ADR-0083 (options 1A + 2A + 3A).

## Assets and trust boundaries

Assets: local filesystem and environment secrets; audio output and consent
state (ADR-0008/0012 in `strdl-nvim`); hidden Node/Chromium helper integrity
(ADR-0071); MCP stdout JSON-RPC channel; author-supplied Strudel source.

Trust boundaries:

1. MCP client → `strudel-mcp` over stdio JSON-RPC (input validated, no
   execution).
2. `strudel-mcp` → `strdl-nvim` helper loopback listener (token-authenticated
   local JSON-lines; new boundary introduced by A1).
3. Helper → evaluated JavaScript inside Chromium page (existing sandbox).
4. Neovim operator → `:StrdlGrantMcpEval` / `:StrdlRevokeMcpEval` consent
   commands.

Adversary model: untrusted Strudel/JavaScript source submitted via an MCP
client; a local loopback process without the grant token; malicious network
sample-map URLs embedded in source; accidental resource exhaustion from live
coding.

## Threats and mitigations

- **File or environment exfiltration from evaluated JS:** helper sandbox and
  ADR-0071 launch policy; no environment variables, credentials or arbitrary
  filesystem paths passed into evaluated code; no shell execution.
- **Outbound network requests from user source:** offline-by-default muted
  path; static network-map detection before evaluation (3A below) with an
  explicit `network_samples_blocked` note; Phase 1 must verify Chromium
  network egress is disabled for the muted page, not just statically checked.
- **CDP listener or sandbox weakening:** reject `--remote-debugging-*`,
  `--remote-allow-origins`, `--no-sandbox`, `--disable-web-security` and
  `--disable-site-isolation-trials`; no CDP TCP port is opened.
- **Resource exhaustion (loops, huge event streams):** `max_source_bytes`,
  `max_ms`, `max_events`, one in-flight evaluation, cancellation and kill on
  timeout or breach; bounded event field lengths.
- **Token theft or replay by a local process:** 256-bit random token,
  loopback-only binding (`127.0.0.1` ephemeral port), constant-time
  comparison, never logged, 300-second idle TTL, revoked on explicit command,
  `VimLeavePre` or disable.
- **Unauthorized audio playback:** muted path never touches audio consent and
  never starts a set; every success response asserts `audible: false`.
- **stdout pollution / protocol confusion:** evaluation never writes to MCP
  stdout; helper stdout keeps `strdl/1` envelopes.
- **Cross-session leakage:** ephemeral port and token scoped to one Neovim
  session; no retained events or grants across sessions.
- **Silent failures or false completeness:** structured error codes,
  `truncated`, `network_samples_blocked`, `evaluated: true` and
  `audible: false` on every success; errors never become empty results.

## Pinned wire envelope

Transport: newline-delimited UTF-8 JSON over `127.0.0.1:<ephemeral-port>`
only. `strudel-mcp` refuses non-loopback endpoints; listener refuses
non-loopback binds. Unknown fields are rejected.

Request (all fields required):

```json
{"version":"strdl/1","method":"evaluate_muted","token":"<opaque>",
 "params":{"source":"s(\"bd sd\")","max_events":200,"max_ms":2000}}
```

Bounds: `source` 1..=65536 bytes, `max_events` 1..=200, `max_ms` 1..=5000,
`token` 32..=256 URL-safe characters. No `bufnr`, `autostart` or audio field
is accepted.

Success response:

```json
{"result":{"evaluated":true,"audible":false,"runtime_version":"1.4.0",
 "events":[{"onset":0,"cycle":0,"value":"bd","kind":"sample"}],
 "cycle_duration":1,"truncated":false,"network_samples_blocked":false}}
```

`events` is capped at `max_events`; strings are ≤ 256 bytes and numbers must
be finite; `cycle_duration` may be `null` when undetermined; `truncated` is
true when the cap or timeout truncated output.

Error response:

```json
{"error":{"code":"consent_denied","message":"no active runtime grant"}}
```

Error codes: `consent_denied`, `token_expired`, `timeout`, `sandbox_failure`,
`invalid_params`, `busy`, `internal_error`. `network_samples_blocked` is a
success-response note with bounded partial results, never an empty success.

## Network sample-map detection (3A)

Applied to source text before evaluation, case-insensitive, conservatively:

1. Any `http://` or `https://` URL.
2. Any `strudel.json` reference.
3. `samples('...')` / `samples("...")` string arguments containing `github:`
   or `shabda:` map shortcuts.

Mini-notation `:` is deliberately **not** treated as a network indicator.
When a rule matches, muted evaluation is skipped and the response carries
`network_samples_blocked: true`, `events: []` and an explicit note; no
partial claim of completeness is made. Phase 1 additionally verifies that
the browser context has no network egress during muted evaluation.

## Token and endpoint lifecycle (1A + 2A)

- `editor.mcp.runtime_eval.endpoint` (default `false`) is printed by
  `:checkhealth strdl` and exported as `STRUDEL_MCP_RUNTIME_ENDPOINT`;
  `strudel-mcp` validates loopback host before connecting.
- `:StrdlGrantMcpEval` generates the token and writes it only to the
  allow-listed `runtime_grant` field of the ADR-0082 context snapshot while
  active; it is never printed, logged or placed in an env var.
- `:StrdlRevokeMcpEval`, `VimLeavePre` and disabling
  `editor.mcp.runtime_eval` revoke the token and stop in-flight evaluation.

## Security review result (2026-12-26) — Phase 0 BLOCKED

A read-only security-auditor review of this design, the two ADRs and the
existing `strdl-nvim` helper found that the original A1 design is **not
acceptably isolated for untrusted JavaScript**. Token authentication controls
who may submit code, not what admitted code can do. The reused Chromium page
is unmuted, network-capable and bound to Node `exposeFunction` helpers, with
shared REPL state and no cancellable renderer. Static 3A detection is a user
prefilter, not an egress control.

High-severity findings (must be resolved in the design before Phase 1):

- **F-1 (muted not enforced):** `browser.mjs` explicitly removes
  `--mute-audio`; evaluated JS can call `.play()` / `initAudio()`.
  `audible: false` was an assertion, not an enforced property.
- **F-2 (egress bypass):** `fetch`, `WebSocket`, `import()`, dynamic URL
  construction and startup sample maps (`runtime.network.sample_maps` defaults
  on) bypass static URL checks; browser-level egress denial is required.
- **F-3 (host privileges and Node bindings):** same-user Chromium/Node process
  inherits the environment and exposes `__strdlEmitLog` /
  `__strdlEmitInlineImage` into the page; "no secrets passed in" is not
  sufficient.
- **F-4 (shared page and uncancellable renderer):** a busy loop blocks the
  operator's live-coding REPL; Playwright `page.evaluate()` has no cancellation
  primitive; `max_ms` alone cannot interrupt renderer execution.
- **F-5 (token in frequently rewritten context snapshot):** same-user theft,
  revocation lag, idle-TTL inconsistency and `metadata`/read TOCTOU.

Medium/low findings: F-6 listener framing/connection/rate limits; F-7 ADR-0071
denylist too permissive for muted mode (need strict allowlist and forced
`--mute-audio`); F-8 Phase 0 deferred the real isolation controls; F-9
renderer CPU/memory and persistent timers need process kill and heap limits;
F-10 contradictory `network_samples_blocked` / `evaluated` semantics; F-11
endpoint grammar must be literal `http://127.0.0.1:<port>` only.

Required design revisions (awaiting operator approval before amending D-12
and ADR-0083):

1. Dedicated muted Chromium process with `--mute-audio`, strict flag allowlist
   (ignore operator `launch_args`/`chromium`/`url`/`soundfonts`/`websocket`),
   no Node `exposeFunction` bindings, sanitized environment, heap limit.
2. Browser-enforced egress denial (`sample_maps=0`, blocked routes/CSP,
   verified no startup sample-map or obfuscated network requests).
3. Hard-kill and respawn on timeout or revocation; no shared REPL state.
4. Dedicated `0600` grant channel in a `0700` directory with absolute expiry,
   synchronous revocation, `O_NOFOLLOW` read, and `runtime_grant` stripped
   from every `strudel://session/*` resource projection.
5. Listener pre-parse line cap, connection cap, idle timeout, invalid-token
   backoff, socket rotation on revocation, literal loopback endpoint grammar.
6. Pin one `network_samples_blocked` contract: static prefilter rejection is
   an explicit `evaluated: false` error; browser-level egress blocking sets
   `network_samples_blocked: true` with bounded partial events.

## Phase 0 exit checklist

- [ ] Operator approves the revised isolated-process design above.
- [ ] D-12 and ADR-0083 are amended to match the revised design.
- [ ] Revised threat model, wire envelope and detection rules are reviewed
      with no unresolved high risk.
- [ ] No listener or evaluation endpoint code has been written yet.
