# Third-party notices

This file is a mechanical inventory of license declarations found in the
resolved dependency graph at the time of generation. It is not a legal
determination. Counsel must still review the release as described in
`docs/development/release.md` (D-04/D-10).

Sources: `cargo metadata --format-version 1` and installed npm `package.json`
files. SPDX expressions are reproduced as declared by each package.

## Project code

`strudel-core`, `strudel-integrations`, `strudel-mcp` and `strudel-atlas` are
AGPL-3.0-or-later. The full project license text is in `LICENSE`.

## Rust dependencies by declared license

### AGPL-3.0-or-later (5)

- strudel-atlas 0.1.0
- strudel-core 0.1.0
- strudel-integrations 0.1.0
- strudel-mcp 0.1.0
- tree-sitter-strudel 2.2.1

### Apache-2.0 (3)

- rmcp 3.16.0
- rmcp-macros 3.16.0
- unicode-general-category 1.1.0

### Apache-2.0 OR MIT (7)

- equivalent 1.0.3
- indexmap 2.15.0
- pin-project-lite 0.2.19
- portable-atomic 1.15.0
- portable-atomic-util 0.2.8
- utf8parse 0.2.2
- uuid 1.26.1

### Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT (1)

- wasi 0.11.1+wasi-snapshot-preview1

### MIT (24)

- bytes 1.12.2
- darling 0.24.1
- darling_core 0.24.1
- darling_macro 0.24.1
- matchers 0.2.0
- mio 1.2.6
- nu-ansi-term 0.50.3
- schemars 1.2.3
- schemars_derive 1.2.3
- sharded-slab 0.1.7
- slab 0.4.12
- strsim 0.11.1
- tokio 1.55.0
- tokio-macros 2.7.2
- tokio-util 0.7.20
- tracing 0.1.45
- tracing-attributes 0.1.32
- tracing-core 0.1.37
- tracing-log 0.2.0
- tracing-subscriber 0.3.24
- tree-sitter 0.25.10
- tree-sitter-language 0.1.7
- valuable 0.1.1
- zmij 1.0.23

### MIT OR Apache-2.0 (74)

- anstream 1.0.1
- anstyle 1.0.15
- anstyle-parse 1.0.1
- anstyle-query 1.1.6
- anstyle-wincon 3.0.12
- anyhow 1.0.105
- base64 0.23.1
- bumpalo 3.20.4
- cc 1.15.0
- cfg-if 1.0.5
- clap 4.6.10
- clap_builder 4.6.10
- clap_complete 4.6.12
- clap_derive 4.6.9
- clap_lex 1.1.2
- colorchoice 1.0.6
- dyn-clone 1.0.20
- errno 0.3.15
- find-msvc-tools 0.1.18
- futures 0.3.34
- futures-channel 0.3.34
- futures-core 0.3.34
- futures-executor 0.3.34
- futures-io 0.3.34
- futures-macro 0.3.34
- futures-sink 0.3.34
- futures-task 0.3.34
- futures-util 0.3.34
- getrandom 0.4.4
- hashbrown 0.17.2
- heck 0.5.0
- is_terminal_polyfill 1.70.2
- itoa 1.0.19
- js-sys 0.3.107
- lazy_static 1.5.1
- libc 0.2.192
- log 0.4.35
- once_cell 1.21.4
- once_cell_polyfill 1.70.2
- pastey 0.2.3
- percent-encoding 2.3.2
- proc-macro2 1.0.107
- quote 1.0.47
- ref-cast 1.0.27
- ref-cast-impl 1.0.27
- regex 1.13.2
- regex-automata 0.4.19
- regex-syntax 0.8.12
- rustversion 1.0.23
- serde 1.0.230
- serde_core 1.0.230
- serde_derive 1.0.230
- serde_derive_internals 0.30.0
- serde_json 1.0.157
- shlex 2.0.1
- signal-hook-registry 1.4.9
- smallvec 1.16.7
- socket2 0.6.7
- streaming-iterator 0.1.9
- syn 2.0.119
- syn 3.0.10
- thiserror 1.0.69
- thiserror 2.0.21
- thiserror-impl 1.0.69
- thiserror-impl 2.0.21
- thread_local 1.1.10
- wasm-bindgen 0.2.130
- wasm-bindgen-macro 0.2.130
- wasm-bindgen-macro-support 0.2.130
- wasm-bindgen-shared 0.2.130
- windows-link 0.101.0
- windows-link 0.2.1
- windows-sys 0.101.0
- windows-sys 0.61.2

### Other declared expressions

- `(MIT OR Apache-2.0) AND Unicode-3.0`: unicode-ident 1.0.27, unicode-normalization 0.1.26
- `MIT OR Apache-2.0 OR LGPL-2.1-or-later`: r-efi 7.2.0
- `MIT/Apache-2.0`: ident_case 1.0.1
- `Unlicense OR MIT`: aho-corasick 1.1.5, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.4
- `Zlib`: foldhash 0.2.0
- `Zlib OR Apache-2.0 OR MIT`: tinyvec 1.13.3

## npm dependencies by declared license

### AGPL-3.0-only

- strudel-formatter 0.1.0
- tree-sitter-strudel 2.0.3

### AGPL-3.0-or-later

- strudel-lsp-server 1.7.0
- tree-sitter-strudel 2.2.1

The installed AGPL npm packages ship their own `LICENSE` files. If `node_modules/`
is bundled in a distribution, preserve those files.

### MIT

- node-addon-api 8.9.2
- node-gyp-build 4.8.4
- tree-sitter 0.25.1
- vscode-jsonrpc 10.0.1
- vscode-languageserver 11.0.1
- vscode-languageserver-protocol 3.18.6
- vscode-languageserver-textdocument 1.0.16
- vscode-languageserver-types 3.18.6

## Collected license texts

`licenses/INDEX.md` lists the license text files staged from the resolved Rust
and npm dependency graph, and explicitly names packages that ship only a
declared SPDX expression without a license text file. Regenerate with
`make license-texts` (also run by `make package`).

## Source offer

The corresponding source for this project is offered at:

https://github.com/PedroZappa/strudel-mcp

This URL is also recorded in the workspace crate metadata (`repository`) and in
`docs/development/release-notes-template.md`. A release must
reference this URL, include `LICENSE` and this notice, and pin the exact source
revision.

## Outstanding

- Counsel review of AGPL-3.0-only / AGPL-3.0-or-later compatibility,
  combined-work scope and network-service applicability before publication
  (D-04/D-10). This is engineering risk assessment, not legal advice.
