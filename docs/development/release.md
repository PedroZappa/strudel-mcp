# Phase 6 — release plan

Status: **0.1.0 released at `v0.1.0` on 2026-12-26**
(https://github.com/PedroZappa/strudel-mcp/releases/tag/v0.1.0). D-09 chose to publish
`strudel-atlas` to crates.io and pin it; D-10 chose the public repository as
the AGPL source offer. This document owns the release checklist; decisions are
recorded in `docs/architecture/decisions.md` as D-09 and D-10.

## Current state

- Workspace builds and `make check` passes: 59 tests, Clippy clean.
- Release binary: `target/release/strudel-mcp`, about **10.0 MB** on Linux x64.
- `LICENSE` contains the full AGPL-3.0 text with project attribution.
- Atlas data, manifest and source catalog are embedded at compile time; the
  released binary does not need a runtime `data/` directory.
- Node backends are pinned in `package.json`: `strudel-lsp-server@1.8.0`,
  `strudel-formatter@0.2.0` (both AGPL-3.0-or-later, sharing
  `tree-sitter-strudel@2.2.1`). `node_modules` is gitignored.
- Default backend paths are computed from `CARGO_MANIFEST_DIR`, which works in
  this checkout but needs configuration in an installed layout.
- The Atlas crate is pinned from crates.io as `strudel-atlas =0.2.0`
  (`checksum bee3e238d6f390f3fd90e89441e052f272a5618b3129d3f1cfc3ed1bba0c593d`,
  upgraded after `v0.1.0` shipped with `=0.1.0`); a clean-checkout `make check`
  passes with no sibling Atlas checkout.

## Blocking decisions

### D-09 — Atlas dependency for release

| Option | Pros | Cons |
|---|---|---|
| Publish `strudel-atlas` to crates.io | Normal `Cargo.toml` dependency; independent builds | Requires owner action and a release of another project; version pinning |
| Vendor the Atlas crate into this repository | Self-contained source tree; no external checkout | Duplicates code; must mirror upstream changes and notices |
| Git dependency pinned to a revision | No crates.io release needed | Requires network at build time; commit must be stable |
| Keep path dependency and document the monorepo checkout | No new work | Released binary cannot be rebuilt from this repository alone |

**Decision (owner):** publish Atlas to crates.io and pin a released version.
**Resolved (2026-12-22):** `strudel-atlas 0.1.0` was published, pinned as
`=0.1.0` in `crates/strudel-integrations/Cargo.toml`, and verified from a clean
checkout.

### D-10 — AGPL release compliance

The project links AGPL-3.0-or-later Atlas and tree-sitter code, ships
AGPL-3.0-or-later LSP and formatter backends, and has no AGPL-3.0-only packages
in its resolved graph. AGPL distribution normally requires source availability
and preservation of notices.
`LICENSE` and embedded source attribution are present, but the release must
state how the corresponding source is offered and include upstream notices.

| Option | Notes |
|---|---|
| Public repository as the source offer | Already public at `github.com/PedroZappa/strudel-mcp`; document it in release notes and binary metadata |
| Source archive alongside each release | More explicit; needs a repeatable packaging step |
| Legal review before publishing | Required regardless of option chosen |

**Decision (owner):** use the public repository as the source offer. Release
notes must state `github.com/PedroZappa/strudel-mcp`, retain `LICENSE` and
upstream attribution, and record that legal review is still required before
publication. This is engineering risk assessment, not legal advice.

## Runtime distribution

- The binary alone covers tools and resources backed by Atlas/tree-sitter.
- `strudel_validate`, `strudel_diagnostics`, `strudel_explain` and
  `strudel_format` need Node 24/26 plus the pinned npm packages. When those are
  missing, they return `backend_unavailable` tool errors; other tools keep
  working.
- A release should either:
  1. bundle a `node_modules/` directory and expose a configurable backend root, or
  2. require the user to run `npm ci` in an installed directory.
- Defaults are overridable via `STRUDEL_MCP_LSP_COMMAND`,
  `STRUDEL_MCP_NODE_RUNTIME`, `STRUDEL_MCP_FORMATTER_BRIDGE`,
  `STRUDEL_MCP_ATLAS_DATA_ROOT` and the `STRUDEL_MCP_MAX_*` limits. The staged
  package under `dist/strudel-mcp/` includes the pinned npm manifests and bridge
  script for an installed layout.

## Cross-platform considerations

| Platform | Rust binary | Native parser | Node backends |
|---|---|---|---|
| Linux x64 | Verified locally | Builds via `cc` (GCC 16.2.1) | Prebuild present |
| macOS arm64 | Not tested | Needs C compiler | Prebuild present |
| Windows x64 | Not tested | Needs MSVC `cc` | Prebuild present |

Cross-platform builds need CI or at least a build matrix before being advertised.
The tree-sitter crate builds C at compile time; a C compiler is required.

**Decision (2026-12-22):** 0.1.0 ships Linux x64 only. Local toolchain has
`rustc`/`cargo 1.100.1`, `cc`/`clang`, no `rustup`, `zig` or `mingw-w64`; a
macOS/Windows CI build matrix is deferred until after the first release.

## Release gate

Canonical entry point is the `Makefile`:

```sh
make help
make check          # fmt-check + check + clippy -D warnings + test
make build-release
make verify         # check + build-release
```

Before any push: `git add -A`, `make check`, `git diff --cached --check`, then
`git push`. Never commit or push without explicit per-command approval.

## Versioning and changelog

- Chosen version for the first release: `0.1.0`; `CHANGELOG.md` has a
  `[0.1.0] - 2026-12-22` entry and release notes are staged as
  `dist/strudel-mcp/RELEASE_NOTES.md`.
- Chosen channel: GitHub release of the staged `dist/strudel-mcp/` directory.
  Crates.io publication of `strudel-mcp` is not part of this release.
- Planned tag: `v0.1.0` on the release commit. No commit, tag or publication is
  authorized until the legal review clears the release and the operator approves
  each Git command explicitly.

## Implementation checklist (0.1.0, historical)

The `v0.1.0` release was published on 2026-12-26; see
[`../archive/PHASE-6-2026-12-26.md`](../archive/PHASE-6-2026-12-26.md).
Current outstanding items are in [`ROADMAP.md`](../../ROADMAP.md).

- [x] Add runtime configuration for the LSP command, Node runtime, formatter
      bridge, limits and optional Atlas data root via `STRUDEL_MCP_*` variables.
- [x] Add a packaging target that stages the release binary, LICENSE, README,
      CHANGELOG, pinned npm manifests, bridge script, OpenCode example and
      release-notes template under `dist/strudel-mcp/`.
- [x] Verify the packaged binary honors environment overrides by formatting a
      snippet through the staged bridge script.
- [x] Generate `THIRD_PARTY_NOTICES.md` from `cargo metadata` and installed npm
      manifests, and include it in the staged package.
- [x] Replace the path dependency with the pinned crates.io version (`=0.1.0`)
      and verify a clean-checkout build (2026-12-22).
- [ ] Complete the legal review recorded in D-04/D-10 before publication.
- [x] Select version `0.1.0`, update `CHANGELOG.md`, stage release notes, and
      choose the GitHub release channel with explicit approval (2026-12-22).
- [ ] Complete legal review (D-04/D-10), then commit, tag `v0.1.0` and publish
      the staged directory with explicit per-command approval.
- [x] Decide platform scope for 0.1.0: Linux x64 only; macOS/Windows CI matrix
      deferred (2026-12-22).

## Next release: `0.2.0` (prepared, pending tag/push authorization)

- `dev` was fast-forward merged into local `main` at `0e023fd` on
  2026-12-28 after separate per-command operator approvals. `origin/main`
  remains at `00d0d02`; no tag or push has been authorized.
- Gates cleared: R-16 (5/5 manual wizard verdicts, independent security
  re-review, F-A1/F-A2/H-1/H-2 fixes, operator residual-risk acceptance
  recorded as Zedro, 2026-12-28), R-21 (Atlas `0.2.0` crates.io provenance,
  `../strudel-atlas` A-12), and the D-04/D-10 legal review (operator-recorded
  clearance 2026-12-28).
- `CHANGELOG.md` carries the `0.2.0` entry; `make verify` and `make package`
  refresh the staged Linux x64 distribution under `dist/strudel-mcp/`.
- Tag `v0.2.0`, commit of the final release change and push each require
  separate explicit operator approval.
