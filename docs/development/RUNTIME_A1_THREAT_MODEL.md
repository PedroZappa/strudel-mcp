# A1 Phase 0 — Threat model, wire envelope and enforcement policy

**Status:** reconciled Phase 0 design artifact for security re-review; **no
listener or runtime code is authorized by this document alone**. Implements
the Phase 0 gate in [`RUNTIME_A1_PLAN.md`](RUNTIME_A1_PLAN.md) for accepted
D-12 and `strdl-nvim` ADR-0083 (options 1A + 2A + 3A, framing N-1 and
same-UID trust policy N-2 approved 2026-12-26).

## Assets and trust boundaries

Assets: local filesystem and environment secrets; audio output and consent
state (ADR-0008/0012 in `strdl-nvim`); hidden Node/Chromium helper integrity
(ADR-0071); MCP stdout JSON-RPC channel; author-supplied Strudel source.

Trust boundaries:

1. MCP client → `strudel-mcp` over stdio JSON-RPC (input validated, no
   execution).
2. `strudel-mcp` → dedicated muted helper listener over raw loopback TCP
   NDJSON with token auth and generation epoch.
3. Muted helper → evaluated JavaScript in a dedicated Chromium process with
   `--mute-audio`, no Node bindings and hard egress denial.
4. Neovim operator → `:StrdlGrantMcpEval` / `:StrdlRevokeMcpEval` consent
   commands.

Adversary model: untrusted Strudel/JavaScript source submitted via an MCP
client is treated as hostile even when a valid grant is presented; a local
process on the same UID is **explicitly out of scope** (see Trust policy).

## Trust policy (N-2, operator-approved)

A same-UID local process can already read Neovim state, the helper's stdio
pipe and MCP's environment; a `0600` grant file does not materially raise
that existing bar. OS-level isolation of same-UID processes is therefore
**out of scope** for A1, consistent with `strdl-nvim`'s ADR-0071 operator
trust model. Cross-user protection still holds.

Protocol hardening compensates within that scope:

- Random 256-bit token, absolute expiry ≤ 60 s (no idle renewal),
  listener-side expiry enforcement.
- Dedicated `0600` grant file in a `0700` directory, never the ADR-0082
  context snapshot; never logged, passed in argv/env, or projected into any
  `strudel://session/*` MCP resource.
- Neovim writes atomically (temp + rename); `strudel-mcp` opens with
  `O_RDONLY|O_NOFOLLOW|O_CLOEXEC` and `fstat` checks uid/mode/size on the fd,
  not `fs::metadata` on the path.
- Revoke unlinks + atomically clears the file, rotates the listening socket
  and increments a generation epoch checked at admission and before response
  commit; explicit revocation control message triggers process-tree kill and
  acknowledgement before reporting revoked.

## Threats and mitigations

- **File or environment exfiltration from evaluated JS:** dedicated Chromium
  launched with sanitized `env` allowlist (drop `HTTP_PROXY`, `ALL_PROXY`,
  `CHROMIUM_PATH`, `SSH_AUTH_SOCK`, keyring vars), no Node `exposeFunction`
  or `addInitScript` bindings, no shell, pinned Playwright bundled executable,
  restricted cwd/temp and browser-enforced egress denial (below).
- **Outbound network requests / DNS / WebRTC:** two-layer egress denial —
  Playwright `context.route('**/*')` and `routeWebSocket('**/*')` abort,
  `serviceWorkers: 'block'`, `acceptDownloads: false`, CSP on the document
  response (`connect-src 'none'`, `worker-src 'none'`, `form-action 'none'`,
  `default-src 'self'` with local asset allowances), navigation allowlist
  restricted to the local asset origin, plus
  `--host-resolver-rules="MAP * 0.0.0.0, EXCLUDE 127.0.0.1"` and
  `--force-webrtc-ip-handling-policy=disable_non_proxied_udp` (N-7, blocking
  UDP/IP-literal ICE egress).
- **Unmuted or host-peripheral playback:** dedicated Chromium with forced
  `--mute-audio`, counter to Playwright's autoplay default; feature disables
  for MIDI/HID/USB/serial/Bluetooth/capture; playback entrypoints
  (`play`, `start`, `initAudio`, `setPattern`) stripped from the muted eval
  scope. `audible: false` derives from enforced configuration; verification
  asserts no audible output, not an assumed `AudioContext` state.
- **CDP listener or sandbox weakening:** strict muted flag allowlist (empty
  operator `launch_args`, ignore operator `chromium`/`url`/`soundfonts`/
  `websocket` overrides); reject `--remote-debugging-*`,
  `--remote-allow-origins`, `--no-sandbox`, `--disable-setuid-sandbox`,
  `--no-zygote`, `--single-process`, `--disable-web-security`,
  `--disable-site-isolation-*`, `--allow-file-access-from-files`,
  `--proxy-server`, `--host-resolver-rules` overrides,
  `--ignore-certificate-errors` and `--js-flags` overrides (except the pinned
  muted heap flag). No CDP TCP port.
- **Resource exhaustion and renderer hangs:** pinned JS heap flag
  (`--js-flags=--max-old-space-size=<N>`), RSS ceiling, `max_ms` ≤ 5000,
  `max_events` ≤ 200, `source` ≤ 65536 bytes;
  on timeout or revocation kill the whole process group (`SIGTERM` grace →
  `SIGKILL`), reap, confirm exit, then respawn with exponential backoff and a
  failure threshold that disables the endpoint.
- **Listener exhaustion:** raw TCP NDJSON caps pinned below.
- **stdout pollution / protocol confusion:** evaluation never writes to MCP
  stdout; helper stdout keeps `strdl/1` envelopes.
- **Silent failures or false completeness:** explicit error codes,
  `truncated`, `evaluated`, `audible: false` and explicit network-block
  reporting; errors never become empty success results.

## Pinned wire envelope and listener caps (N-1)

Transport: **raw TCP NDJSON over `127.0.0.1:<1..65535>`** only. Endpoints
are written as `127.0.0.1:<port>` (no `http://` scheme, no `localhost`, no
IPv6 aliases, no userinfo, path, query, fragment or redirects). Cap:
≤ 64 KiB line before parsing, ≤ 4 concurrent connections, ≤ 5 s idle read,
≤ 2 requests per connection, ≤ 10 requests/second, JSON depth ≤ 8, unknown
fields rejected, invalid-token exponential backoff, socket rotation on
revoke with generation epoch.

Request (all fields required):

```json
{"version":"strdl/1","method":"evaluate_muted","token":"<opaque>",
 "generation":1,
 "params":{"source":"s(\"bd sd\")","max_events":200,"max_ms":2000}}
```

Bounds: `source` 1..=65536 bytes, `max_events` 1..=200, `max_ms` 1..=5000,
`token` 32..=256 URL-safe characters. No `bufnr`, `autostart` or audio field
is accepted.

Success response (only when evaluation actually ran):

```json
{"result":{"evaluated":true,"audible":false,"runtime_version":"1.4.0",
 "events":[{"onset":0,"cycle":0,"value":"bd","kind":"sample"}],
 "cycle_duration":1,"truncated":false,"network_samples_blocked":false}}
```

`events` is capped at `max_events`; strings ≤ 256 bytes and numbers must be
finite; `cycle_duration` may be `null`; `truncated` is true when the cap or
timeout truncated output or browser egress blocking dropped requests.

Error response:

```json
{"error":{"code":"consent_denied","message":"no active runtime grant"}}
```

Error codes: `consent_denied`, `token_expired`, `generation_stale`,
`network_samples_blocked`, `timeout`, `sandbox_failure`, `invalid_params`,
`busy`, `internal_error`.

Revocation control method (pin for Phase 1):
`{"version":"strdl/1","method":"revoke","token":"<opaque>","generation":N}`
→ `{"result":{"revoked":true,"generation":N}}`; the listener kills the muted
process group, rotates the socket, increments the generation epoch, sends the
ack and closes. Revocation is not reported complete until the ack arrives.

## Network sample-map policy (3A, N-6)

1. **Static prefilter (coarse user-facing check, not a security control):**
   case-insensitive detection of `http(s)://`, `strudel.json`, and
   `samples('...')` / `samples("...")` arguments containing `github:` or
   `shabda:`. Mini-notation `:` is not treated as a network indicator. On a
   match, return an explicit **error** `network_samples_blocked` with
   `evaluated: false` and no events — never an empty success.
2. **Browser-enforced denial (authoritative security control):** if source
   passes the prefilter but attempts obfuscated egress (`fetch`,
   `WebSocket`, dynamic URL, `import()`, WebRTC), the browser-layer controls
   abort the request and the success response sets
   `network_samples_blocked: true`, `truncated: true` with bounded partial
   events. Never claim complete results.

## Phase 0 exit checklist

- [x] Operator approves dedicated-process design, raw TCP NDJSON (N-1) and
      same-UID out-of-scope residual risk with protocol hardening (N-2).
- [x] Threat model operative sections reconciled with D-12 and ADR-0083
      (endpoint grammar, ≤ 60 s grant, error-code semantics).
- [ ] Amended D-12 and ADR-0083 committed in both repositories.
- [x] Reconciled design passed final security re-review on 2026-12-26 with no
      unresolved high risk; N-7 WebRTC mitigation and revocation control
      schema folded into this document for Phase 1.
- [x] No listener or evaluation endpoint code has been written yet.

## Review history

- First review (2026-12-26) blocked the initial A1 draft on F-1..F-5
  (unmuted shared page, egress bypass, host bindings, uncancellable renderer,
  snapshot token) plus F-6..F-11.
- Second review (2026-12-26) confirmed the revised architecture but blocked
  on N-1 framing contradiction, N-2 same-UID trust, N-3 egress specifics,
  N-4 mute/flag specifics, N-5 kill precision and N-6 document consistency.
- Final review (2026-12-26): **PASS** — N-1..N-6 resolved or explicitly
  operator-accepted, no high-severity issue remains; Phase 0 accepted and
  Phase 1 may begin. Non-blocking N-7 (WebRTC/UDP) mitigation and the
  `revoke` control schema were folded into this document.

## Residual-risk acceptance (2026-12-28)

After the independent security re-review and the F-A1/F-A2 and H-1/H-2
fixes recorded in [`RUNTIME_A1_PLAN.md`](RUNTIME_A1_PLAN.md), the operator
explicitly accepts the remaining A1 residual risks:

- Same-UID local processes remain out of scope (N-2), with cross-user
  isolation and listener-side expiry still enforced.
- The security audits were internal to the two project workflows; an
  independent read-only re-review found no confirmed token leak, audio
  bypass or external egress bypass and no High/Critical issue.
- **Update 2026-12-29 (ADR-0087 accepted, R-143):** the muted browser now
  loads a dedicated minimal entrypoint (`/muted.html`,
  `/muted-entrypoint.mjs`) with an asset allowlist that excludes the operator
  REPL page and editor/visual helper modules, while keeping `--mute-audio`,
  `autostart: false`, stripped audio globals, `speechSynthesis.speak` stub,
  CSP and browser-enforced egress denial. The Strudel REPL still compiles the
  request's `source` as arbitrary JavaScript, so containment rests wholly on
  muted Chromium isolation, egress denial and process kill; the reduction is
  the removed DOM/editor/visual surface. `make mcp-runtime-manual` (5 cases)
  and an independent security re-review must pass on the new entrypoint before
  a release carrying it is published.
- Static URL detection is a coarse prefilter only; security relies on
  Playwright route/WebSocket abort, CSP, host-resolver rules,
  `--no-proxy-server` and WebRTC UDP policy. Live TTS-audio and active
  proxy/WebRTC-over-TCP probing remain unverified.
- F-A4 Low process-leak edge cases (abandoned Chromium on launch timeout
  and Lua SIGKILL stop path) remain follow-ups.

**Accepted by:** Zedro (repository commit author identity)
**Date:** 2026-12-28
