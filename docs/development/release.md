# Phase 6 — release plan (proposal)

Status: **planning only**. No release has been cut and no publish/vendoring
decision has been made. This document owns the release checklist; open choices
are recorded in `docs/architecture/decisions.md` as D-09 and D-10.

## Current state

- Workspace builds and `make check` passes: 49 tests, Clippy clean.
- Release binary: `target/release/strudel-mcp`, about **9.8 MB** on Linux x64.
- `LICENSE` contains the full AGPL-3.0 text with project attribution.
- Atlas data, manifest and source catalog are embedded at compile time; the
  released binary does not need a runtime `data/` directory.
- Node backends are pinned in `package.json`: `strudel-lsp-server@1.5.0`,
  `strudel-formatter@0.1.0`. `node_modules` is gitignored.
- Default backend paths are computed from `CARGO_MANIFEST_DIR`, which works in
  this checkout but needs configuration in an installed layout.
- The Atlas crate is a local path dependency `../../../strudel-atlas`. It is
  **not** on crates.io (`cargo search strudel-atlas` returns no listing), and its
  working tree is actively changing upstream.

## Blocking decisions

### D-09 — Atlas dependency for release

| Option | Pros | Cons |
|---|---|---|
| Publish `strudel-atlas` to crates.io | Normal `Cargo.toml` dependency; independent builds | Requires owner action and a release of another project; version pinning |
| Vendor the Atlas crate into this repository | Self-contained source tree; no external checkout | Duplicates code; must mirror upstream changes and notices |
| Git dependency pinned to a revision | No crates.io release needed | Requires network at build time; commit must be stable |
| Keep path dependency and document the monorepo checkout | No new work | Released binary cannot be rebuilt from this repository alone |

**Decision (owner):** publish Atlas to crates.io and pin a released version. The
owner must perform that release in the Atlas project; until it exists the local
path dependency remains and no independent release build is claimed.

### D-10 — AGPL release compliance

The project links AGPL-3.0-or-later Rust code and ships AGPL npm packages. AGPL
distribution normally requires source availability and preservation of notices.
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
- Default paths must be replaced by runtime configuration for option 1 or 2.
  `BackendConfig` already has `lsp_command` and `node_runtime` fields; add
  environment/CLI configuration in the implementation phase.

## Cross-platform considerations

| Platform | Rust binary | Native parser | Node backends |
|---|---|---|---|
| Linux x64 | Verified locally | Builds via `cc` (GCC 16.2.1) | Prebuild present |
| macOS arm64 | Not tested | Needs C compiler | Prebuild present |
| Windows x64 | Not tested | Needs MSVC `cc` | Prebuild present |

Cross-platform builds need CI or at least a build matrix before being advertised.
The tree-sitter crate builds C at compile time; a C compiler is required.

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

- Workspace version is `0.1.0`; `CHANGELOG.md` has an `Unreleased` section.
- A release needs an explicit version choice, changelog entry, and tag decision.
- No version, tag or publication is authorized by this plan.

## Implementation checklist

- [x] Add runtime configuration for the LSP command, Node runtime, formatter
      bridge, limits and optional Atlas data root via `STRUDEL_MCP_*` variables.
- [x] Add a packaging target that stages the release binary, LICENSE, README,
      CHANGELOG, pinned npm manifests, bridge script, OpenCode example and
      release-notes template under `dist/strudel-mcp/`.
- [x] Verify the packaged binary honors environment overrides by formatting a
      snippet through the staged bridge script.
- [x] Generate `THIRD_PARTY_NOTICES.md` from `cargo metadata` and installed npm
      manifests, and include it in the staged package.
- [ ] Wait for the Atlas owner to publish a crates.io release, then replace the
      path dependency with a pinned version and verify a clean-checkout build.
- [ ] Complete the legal review recorded in D-04/D-10 before publication.
- [ ] Select a version, update CHANGELOG, and decide tag/publish channel with
      explicit approval.
- [ ] Decide whether to build/test macOS and Windows before advertising them.
