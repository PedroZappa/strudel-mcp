# Architectural decision log

Status: the owner answered D-01 through D-04 and D-07 through D-08 on
2026-12-21. D-05 and D-06 are working assumptions pending objection. Records
follow context → options → decision → consequences. Decisions authorize design;
they do not authorize implementation.

## D-01 — Atlas licensing and redistribution

**Context.** `strudel-atlas` 0.1.0 has no `LICENSE` file, no `license` field in
`Cargo.toml`, no copyright header, and a single source record with `license:
null`. All 91 entities are `documentation_derived`. Embedding or shipping
`generated/dataset.json` in a released MCP binary redistributes that content.

**Options.**
1. Ask the Atlas owner to add an explicit license and attribution, then embed.
2. Avoid redistribution: require a runtime data root supplied by the user.
3. Treat local development as distinct from distribution and defer the
   question until Phase 6.

**Decision (owner, 2026-12-21).** Option 1: ask the Atlas owner first.

**Recheck (2026-12-21).** Commit `91075fa` adds `LICENSE` (full AGPL v3,
copyright 2026-present Zedro), `license = "AGPL-3.0-or-later"` in `Cargo.toml`, and
a README license section. The missing-license blocker is resolved. Redistribution
and embedding are permitted under AGPL-3.0-or-later; compliance (license notices,
source availability, attribution) is now required of any derivative work.
Commit `0967b9f` subsequently populated the source catalog and pushed both
commits; `main` is in sync with `origin/main`.

**Consequences.** Embedding is legally possible subject to AGPL compliance.
D-07 settled this project's license as AGPL-3.0-or-later; D-08 confirmed source-level
attribution.

## D-02 — Atlas dataset access mode

**Context.** `Atlas::open(root)` needs `data/` and `sources/` at runtime.
Committed `generated/dataset.json` is standalone but loses `upstream_version`
on 18 package records. Upstream later added `Atlas::from_json`/
`Atlas::from_entities`, which remove the need for our own ID/alias index; the
Phase 2 adapter was updated to use them.

**Options.**
1. Embed generated JSON, deserialize to `Vec<Entity>`, use
   `search_entities`, add a thin ID/alias/relationship adapter.
2. Use `Atlas::open` with a configured data root, accepting a sidecar data
   directory.
3. Support both, selected by configuration.

**Decision (owner, 2026-12-21).** Option 1: embed the generated JSON, conditional
on D-01. Option 2 may remain a fallback when raw fields or the full API are
needed. Keep the artifact generated, never hand-edited, and record its source
version.

**Consequences.** The adapter embeds the generated JSON and uses upstream
`Atlas::from_json`/`Atlas::from_entities`, so no local ID/alias index is
needed. Implementation can proceed locally; distribution still depends on D-03.

## D-03 — Atlas dependency source and distribution

**Context.** `strudel-atlas` is not published on crates.io and has no
publication metadata. A path dependency requires the sibling checkout at build
time, which breaks independent distribution.

**Options.**
1. Keep a path dependency for development, then ask the owner to publish or
   add a vendored copy before release.
2. Vendor the crate source into this repository (requires D-01 resolution).
3. Depend on a git revision (requires network at build time).

**Decision (owner, 2026-12-21, reopened).** Use a **path dependency** to
`../strudel-atlas` for development. Publication or vendoring must be decided
before release. A git dependency is not chosen. The license and source-catalog
commits (`91075fa`, `0967b9f`) are on `origin/main` and the working tree is
clean, so the local checkout is a stable build input.

**Consequences.** `strudel_lookup` returns to milestone 1. Independent
distribution remains blocked until publication or vendoring is chosen.

## D-04 — AGPL-3.0-or-later posture

**Context.** `strudel-atlas` 0.1.0, `tree-sitter-strudel` 2.2.1 (linked into
the Rust binary), `strudel-lsp-server` 1.8.0, `strudel-formatter` 0.2.0, and
this project all declare **AGPL-3.0-or-later** (earlier `tree-sitter-strudel`
1.1.x releases were MIT but lack the current mini CST).
Spawning a separate process over stdio is commonly treated differently from
linking, but embedding or redistributing upstream code or generated snapshots
may create distribution obligations. This is an engineering risk assessment,
not legal advice.

**Options.**
1. Accept AGPL-3.0-or-later for the whole MCP project; use all four components.
2. Keep AGPL components at arm's length where possible: LSP and formatter as
   subprocesses, but tree-sitter still linked for structural parsing.
3. Avoid linking AGPL code: drop tree-sitter parsing and rely only on LSP
   projections; accept a weaker `strudel_inspect` and no raw CST.
4. Request a different license or a maintained MIT-compatible grammar line
   from the parser owner.

**Decision (owner, 2026-12-21).** Option 2: link the parser and keep the LSP and
formatter at arm's length as subprocesses. Legal review is required before
release, and the project's own license remains to be chosen. Option 4 may be
explored but does not unblock local work.

**Update (2026-12-26).** Upgrading to `strudel-lsp-server@1.8.0` and
`strudel-formatter@0.2.0` removed the last AGPL-3.0-only packages from the
dependency graph: every AGPL component now declares AGPL-3.0-or-later, matching
this project's license.

**Legal clearance (operator, 2026-12-28).** The operator recorded that the
D-04/D-10 legal review of combined-work scope, AGPL §13 applicability and the
public-repository source offer is cleared for `v0.2.0` publication, after
reviewing the engineering evidence checklist (`LICENSE`,
`THIRD_PARTY_NOTICES.md`, pinned manifests, crate `repository` metadata and
binary source-offer log).

**Consequences.** Structural inspection can be implemented now. AGPL questions
remain for release, especially for the linked parser and any embedded generated
snapshots. Option 3 was rejected because it materially weakens inspection.

## D-05 — MCP SDK feature set and chrono

**Context.** `rmcp` 3.16.0's default features include `chrono`; the SDK README
cites RUSTSEC-2026-0543 and recommends disabling it. `chrono` is not needed for
this server's tool set.

**Options.**
1. `default-features = false`, features `["base64", "macros", "server", "transport-io"]`.
2. Use defaults and track the advisory.

**Working assumption (not explicitly confirmed).** Option 1. Pin the lockfile
and review upgrades. Object if this should be revisited.

**Consequences.** `Annotations::for_resource` and `with_timestamp` are
unavailable; they are not required by the planned resources.

## D-06 — Node runtime dependency

**Context.** The LSP requires Node 24 or 26; the formatter requires Node ≥18.
Neither is needed for milestone 1's tree-sitter-only tool.

**Options.**
1. Rust-only milestone 1; introduce Node only with LSP/formatter tools.
2. Require Node from the start and implement all tools early.

**Working assumption (not explicitly confirmed).** Option 1 was followed. In
Phase 3 the operator approved npm installation, Node backends were installed,
and `UnavailableLanguageAnalyzer`/`UnavailableFormatter` preserve graceful
degradation when they are missing.

**Consequences.** Phase 2 remained Rust-only. Phase 3 added the Node-backed
tools with real integration tests.

## D-07 — License of strudel-mcp itself

**Context.** After Atlas added AGPL-3.0-or-later, every component this server links
or embeds declares AGPL-3.0-or-later: Atlas, tree-sitter-strudel 2.2.1,
strudel-lsp-server 1.8.0 and strudel-formatter 0.2.0 all match the project
license.
A distributed binary containing Atlas code and the linked parser is very likely
a derivative work requiring AGPL-3.0-or-later compatibility. The global
engineering standard forbids selecting or changing a project license without
explicit owner approval.

**Options.**
1. License `strudel-mcp` AGPL-3.0-or-later and include required notices.
2. Pause release work for external legal review before choosing.
3. Restructure to avoid linked AGPL code (would remove tree-sitter parsing and
   the Atlas library, materially reducing functionality).

**Decision (owner, 2026-12-21).** Option 1: license `strudel-mcp`
**AGPL-3.0-or-later**. Preserve upstream notices, include the full license text,
and provide source as AGPL requires for distributed binaries.

**Consequences.** No permissive-license path is available while AGPL code is
linked. Release builds must carry the correct `LICENSE`, crate metadata, and
attribution.

## D-08 — Atlas source-level provenance

**Context.** At Phase 0 start, `sources/sources.json` had a single
`official.reference` record with `license: null` and `attribution: null`.
Atlas's own `docs/provenance.md` requires license and attribution checks before
redistributing imported documentation or examples.

**Resolution (2026-12-21).** Commit `0967b9f` populates `sources/sources.json`
with 14 records covering official Strudel documentation, repository, krill
grammar and pinned package manifests. Every record has
`license: "AGPL-3.0-or-later"` and attribution. No owner request is outstanding.

**Consequences.** Preserve source attribution alongside the AGPL notices. Tool
output must continue to surface `verification` (`documentation_derived` for all
current entities) so agents do not over-trust the content.

## D-09 — Atlas dependency form for release

**Context.** D-03 settled the development path dependency but explicitly left
the release form open. Atlas is still unpublished; its working tree is actively
changing upstream.

**Options.** Publish Atlas to crates.io and pin a version; vendor a pinned
snapshot with notices; pin a git revision; or require the monorepo checkout.

**Recommendation.** Publish Atlas to crates.io, then pin the released version.
If the owner declines a release, vendor a pinned snapshot with attribution.

**Decision (owner, 2026-12-21).** Publish Atlas to crates.io and pin a released
version for the MCP release. This requires an owner action in the Atlas project;
this server cannot publish it. Until that release exists, development keeps the
path dependency and no independent release build is claimed.

**Consequences.** Phase 6 packaging waits on the Atlas crates.io release. Once
available, replace the path dependency with a pinned registry version and verify
a clean-checkout build.

**Addendum (2026-12-21).** Atlas exposes its committed dataset, sources and
manifest through the `embedded-data` feature, and the adapter now uses that API.
This removes all `include_str!` paths into a sibling checkout.

**Resolution (2026-12-22).** `strudel-atlas 0.1.0` was published to crates.io
(checksum `b252bb1f18162897220773d1fb557a132bad002ac58f6c54507da4e58e5c892d`).
`crates/strudel-integrations/Cargo.toml` now pins `=0.1.0`; `Cargo.lock` records
the registry source, and a clean-checkout `make check` passes without the sibling
Atlas checkout.

**Addendum (2026-12-26).** `strudel-atlas 0.2.0` was published with official
website guide ingestion (checksum
`bee3e238d6f390f3fd90e89441e052f272a5618b3129d3f1cfc3ed1bba0c593d`). The
pin is now `=0.2.0`; the `v0.1.0` release tag retains `=0.1.0`.

## D-10 — AGPL release compliance

**Context.** The distributed binary links AGPL-3.0-or-later Atlas and
tree-sitter code, and ships AGPL-3.0-or-later LSP backend 1.8.0 plus
AGPL-3.0-or-later formatter 0.2.0 (with parser 2.2.1). `LICENSE` and source
attribution are present, but a release must state how corresponding source is
offered and preserve upstream notices. The `v0.1.0` release used Atlas
`=0.1.0`; subsequent builds use `=0.2.0` (also AGPL-3.0-or-later).

**Options.** Use the public repository as the source offer; ship a source
archive with each release; obtain a legal review before publishing.

**Recommendation.** Use the public repository as the source offer, document it
in release notes, include upstream notices, and obtain legal review before
publishing.

**Decision (owner, 2026-12-21).** Use the public repository as the source offer.
Release notes must state the repository URL, retain `LICENSE` and upstream
attribution, and record that a legal review is still required before
publication.

**Consequences.** No source archive is needed for the first release. Legal review
remains a release gate, not a development blocker. The operator recorded that
this review is cleared for `v0.2.0` on 2026-12-28 (see D-04).

**Addendum (2026-12-28) — coordinated backend pin refresh.** After the `v0.2.0`
release, the pins moved to `tree-sitter-strudel = "=3.0.2"`,
`strudel-lsp-server@1.9.4` and `strudel-formatter@0.3.1` (with a single
deduplicated `tree-sitter-strudel@3.0.2` in the npm tree), while
`strudel-atlas =0.2.0` is unchanged. All components remain
AGPL-3.0-or-later, so D-04, D-07 and D-10 and the recorded `v0.2.0` legal
clearance are unaffected. Parser `3.0.2` is a major CST release adding an
`operator` field on `assignment_expression`, `%`, `&&`, `||`, `??`, compound
assignments, optional calls and Unicode identifiers without new named node
types; the formatter fixes compound-assignment and optional-chaining
formatting, and the pinned server regenerates its real corpus to 484 clean
parses / 0 parser gaps (closing the former `filterHaps`/`register` gaps).
Historical dated paragraphs above and the `v0.1.0`/`v0.2.0` release records
are not rewritten.

## D-11 — Opt-in live editor context bridge

**Context.** AI agents using MCP cannot see the active Strudel buffer, cursor,
selection or editor diagnostics. AGENTS.md §7 and ROADMAP R-13 call for an
optional live context bridge, while §9 forbids arbitrary code execution,
unnecessary filesystem access and unexpected network requests.

**Options.**
1. Bounded, opt-in snapshot file written atomically by `strdl-nvim` and read
   from a single configured path (`STRUDEL_MCP_CONTEXT_FILE`).
2. Custom client→server JSON-RPC notifications over the existing stdio session.
3. Separate local context daemon over a Unix socket.

**Decision (operator, 2026-12-26).** Option 1. `strdl-nvim` writes an
allow-listed JSON snapshot when `editor.mcp.context.enable = true` (default
off); `strudel-mcp` reads only the explicitly configured path on demand.

**Consequences.** The server stays editor-independent, stdio-only and
dependency-free for context; no custom MCP method or daemon is needed.
`SessionContext` uses `deny_unknown_fields`, a 16 KB excerpt bound, 50
diagnostics, a 64 KB snapshot bound and a 30-second freshness TTL. Missing,
stale, malformed or unknown-field snapshots return explicit
`backend_unavailable` / `backend_failed` errors rather than empty results.
Session resources are `strudel://session/{buffer,selection,diagnostics}`.
Neovim keeps its LSP authoritative; the companion writer spec is in
`docs/development/SESSION_CONTEXT_HANDOFF.md` and needs a new ADR in
`strdl-nvim` per ADR-0064.

## D-12 — Opt-in runtime evaluation via the existing isolated helper

**Status:** Accepted (2026-12-26) for design A1 with resolved options 1A + 2A
+ 3A; implementation proceeds in verified phases alongside companion
`strdl-nvim` ADR-0083. This reopens A4 (runtime stays in `strdl-nvim` only)
for the narrow muted read-only endpoint specified below.

**Context.** Tiers 1–3 and Tier 4 B2 give `strudel-mcp` authoritative static
intelligence, but agents still cannot answer "what events does this pattern
actually play?" Runtime evaluation requires executing user-supplied
JavaScript, which `AGENTS.md` §9 forbids in the current server: any future
evaluation must be a separate, explicitly isolated subsystem with an explicit
security requirements review. `strdl-nvim` already owns the only authoritative
Strudel evaluator (hidden Node + Chromium helper, `strdl/1` JSON-lines
protocol, audio consent under ADR-0008/0012, ADR-0071 launch policy rejecting
CDP listeners and sandbox-weakening flags). Upstream `strudel-lsp-server`
ADR-111/113/117 document why static mini semantics cannot infer pitch,
timing, dynamic sample identity or event order without runtime state.

**Options.**
1. **A1 — Reuse `strdl-nvim`'s helper through a narrow, opt-in, muted,
   read-only evaluation endpoint.** No duplicated evaluator or browser.
2. **A2 — Dedicated `strudel-mcp` runtime sidecar.** Independent lifecycle,
   but duplicates bootstrap, isolation flags and licensing review.
3. **A3 — Per-request fresh sandbox.** Strongest isolation, unusable live-coding
   latency.
4. **A4 — Keep runtime in `strdl-nvim` only.** Current accepted posture; agents
   cannot verify events directly.

**Decision (revised after Phase 0 security review, 2026-12-26).** Option A1,
limited to **muted, read-only event analysis in a dedicated isolated
Chromium process**; no audible playback or audio consent is transferred to
MCP, and the operator's live-coding REPL is never shared.

- **Dedicated muted process:** pinned Playwright bundled Chromium launched
  with forced `--mute-audio` and a strict flag allowlist (ignore operator
  `launch_args`, `chromium`, `url`, `soundfonts` and `websocket` overrides;
  counter Playwright's autoplay default; disable MIDI/HID/USB/serial/Bluetooth/
  capture; pin JS heap flag); no `exposeFunction` or `addInitScript` Node
  bridges, sanitized `env` allowlist, restricted cwd/temp. `audible: false`
  derives from enforced configuration (verified as no audible output, not an
  assumed `AudioContext` state).
- **Browser-enforced egress denial:** `sample_maps=0`,
  `serviceWorkers: 'block'`, `acceptDownloads: false`,
  `context.route` + `routeWebSocket` abort, CSP
  (`connect-src 'none'`, `worker-src 'none'`, `form-action 'none'`), local
  asset-only navigation,
  `--host-resolver-rules="MAP * 0.0.0.0, EXCLUDE 127.0.0.1"` and
  `--force-webrtc-ip-handling-policy=disable_non_proxied_udp`. Static URL
  detection (3A) is only a coarse user-facing prefilter, never a security
  control.
- **Hard-kill cancellation:** timeout or revocation kills the whole process
  group (`SIGTERM`→`SIGKILL`), reaps, confirms exit and respawns with
  exponential backoff and a failure threshold that disables the endpoint;
  no cooperative page cancellation, shared REPL state or persisted timers.
- **Contract:** bounded framed JSON over a loopback-only listener, accepting
  `source`, `max_events`, `max_ms` and a valid grant token; returning bounded
  event summaries, cycle duration, `truncated`, `runtime_version`,
  `evaluated: true`, `audible: false`. No general `eval` API and no audio
  start; note that the Strudel REPL compiles the request's `source` as
  arbitrary JavaScript, so containment rests wholly on muted Chromium
  isolation, browser-level egress denial and process kill (F-1 in
  `strdl-nvim` ADR-0083). Prefilter rejection is an explicit `evaluated: false` error;
  browser-blocked egress reports `network_samples_blocked: true` with bounded
  partial events and `truncated: true`.
- **Listener hardening (N-1):** raw TCP NDJSON bound to `127.0.0.1:<port>`
  only (no `http://` scheme, `localhost`, IPv6 aliases, userinfo, path, query
  or redirects); ≤ 64 KiB pre-parse line, ≤ 4 concurrent connections,
  ≤ 5 s idle read, ≤ 2 requests/connection, ≤ 10 requests/s, JSON depth ≤ 8,
  invalid-token backoff, socket rotation + generation epoch on revocation;
  clean MCP stdout and structured errors.
- **Domain:** MCP-independent `PatternRuntime` trait in `strudel-core` with an
  `UnavailablePatternRuntime` fallback so all static tools keep working.

**Resolved sub-decisions (operator, 2026-12-26).**
1. **Endpoint discovery (1A):** explicit `STRUDEL_MCP_RUNTIME_ENDPOINT` as
   `127.0.0.1:<port>` printed by `strdl-nvim` (`:checkhealth strdl` or
   dev-session script). `strudel-mcp` performs no directory scan, socket
   discovery or network lookup; an unset endpoint keeps runtime unavailable.
2. **Grant token (2A, N-2):** `:StrdlGrantMcpEval` generates a random 256-bit,
   session-scoped token for muted read-only event analysis only, with an
   **absolute expiry ≤ 60 s**, never logged, stored in a dedicated `0600`
   file in a `0700` directory (not the ADR-0082 context snapshot), opened
   with `O_NOFOLLOW|O_CLOEXEC` and `fstat` uid/mode/size checks on the fd;
   revoked via unlink + atomic clear, socket rotation and generation epoch on
   `:StrdlRevokeMcpEval`, `VimLeavePre` or disabling
   `editor.mcp.runtime_eval`. Same-UID processes are explicitly out of scope
   (they already control the editor session and helper stdio); cross-user
   isolation and listener-side absolute expiry still apply.
3. **Network sample maps (3A):** offline-by-default muted evaluation with
   browser-enforced egress denial; static prefilter rejection is an explicit
   `network_samples_blocked` error with `evaluated: false`, and browser-level
   blocking reports `network_samples_blocked: true`, `truncated: true` with
   bounded partial results.

**Threat model summary.** Untrusted Strudel JavaScript is treated as hostile
even with a valid grant. Mitigations are the dedicated muted process,
browser-enforced egress denial, no Node bindings, hard-kill cancellation,
sanitized environment, dedicated absolute-TTL grant storage, hardened
loopback listener, strict payload/event bounds and structured errors. See
[`../development/RUNTIME_A1_THREAT_MODEL.md`](../development/RUNTIME_A1_THREAT_MODEL.md).

**Consequences.** Reuses the authoritative evaluator without sharing the
operator's unmuted REPL; requires a dedicated muted helper process, amended
`strdl-nvim` ADR-0083, new domain types and tools, security review,
AGPL/Chromium notices and an opt-in manual wizard. Static-only mode (A4)
remains fully supported when disabled.

## Decision status

| ID | Affects phase | Status |
|---|---|---|
| D-01 | 2, 4, 6 | Resolved: Atlas is AGPL-3.0-or-later; redistributable under AGPL terms |
| D-02 | 1, 2, 4 | Decided: embed generated JSON |
| D-03 | 1, 6 | Resolved: path dependency retired in favor of crates.io `=0.1.0` (D-09) |
| D-04 | 2, 3, 6 | Decided: link parser + subprocesses; legal review before release |
| D-05 | 1 | Working assumption; object if disputed |
| D-06 | 2, 3 | Implemented: npm install approved; graceful fallback when missing |
| D-07 | 6 | Decided: strudel-mcp is AGPL-3.0-or-later |
| D-08 | 6 | Resolved upstream: source catalog has AGPL-3.0-or-later and attribution |
| D-09 | 6 | Resolved: pinned `strudel-atlas =0.1.0` from crates.io; clean-checkout build verified |
| D-10 | 6 | Resolved: public repository as source offer; operator cleared the release on 2026-12-26 |
| D-11 | 7 | Decided: opt-in bounded snapshot file for live editor context |
| D-12 | 4 | Accepted: opt-in muted runtime evaluation via `strdl-nvim` helper (1A+2A+3A) |
