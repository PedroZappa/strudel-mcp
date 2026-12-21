# AGENTS.md — Strudel MCP Server

## 1. Project Identity

**Project:** `strudel-mcp-server`

**Purpose:** Build a standalone Model Context Protocol (MCP) server that exposes Strudel language intelligence, documentation, pattern inspection and development capabilities to AI agents and MCP-compatible applications.

The server is part of a broader Strudel developer-tooling ecosystem, alongside:

- `strudel-atlas` — comprehensive Strudel knowledge and reference system.
- `strudel-lsp-server` — language server and semantic intelligence.
- `tree-sitter-strudel` — Tree-sitter grammar for Strudel.
- `strdl-nvim` — Neovim development environment for Strudel.

The MCP server must provide AI agents with structured access to this ecosystem without duplicating its underlying functionality.

### Core philosophy

The MCP server is an interoperability layer, not a replacement for existing Strudel tooling.

Priorities:

1. Correctness of language understanding.
2. Reuse of existing language intelligence.
3. Structured, predictable and machine-readable outputs.
4. Independence from specific editors and AI clients.
5. Extensibility without unnecessary architectural complexity.
6. Reliable and efficient operation.
7. Excellent documentation and developer experience.

---

## 2. Architectural Principles

### 2.1 Independent project

The MCP server must be independently buildable, testable and distributable.

It must not require Neovim, OpenCode or any particular AI client.

MCP-compatible applications should be able to connect to it using standard protocol mechanisms.

### 2.2 Shared language intelligence

The MCP server must consume existing Strudel intelligence rather than implementing competing versions.

Investigate the existing projects and their available interfaces before deciding how to integrate them.

Expected integration responsibilities:

| Component | Responsibility |
|---|---|
| Strudel Atlas | Documentation, APIs, concepts, examples and reference metadata |
| Strudel LSP | Semantic analysis, diagnostics and language intelligence |
| Tree-sitter Strudel | Structural syntax parsing |
| Mini-notation parser | Mini-notation syntax and structural interpretation |
| Formatter | Consistent Strudel code formatting |
| MCP server | Expose capabilities through MCP |

These are architectural responsibilities, not assumptions that every component already exposes a suitable integration API.

### 2.3 Avoid duplicated implementations

Before implementing any functionality:

1. Investigate whether an existing project already provides it.
2. Identify its public interfaces and integration possibilities.
3. Determine whether an adapter or shared library is appropriate.
4. Document any missing capabilities.
5. Implement new functionality only when necessary.

Do not create a second parser, semantic engine, documentation database or formatter merely to simplify MCP integration.

If an existing dependency cannot be consumed directly, document the limitation and evaluate the smallest maintainable integration solution.

### 2.4 Protocol independence

MCP is the external interface, not the internal architecture.

Internal functionality must remain accessible independently of MCP.

Use a layered architecture that separates:

- Domain models.
- Strudel intelligence integrations.
- Application services.
- MCP protocol implementation.
- Transport and runtime configuration.

MCP-specific types must not unnecessarily leak into the domain layer.

---

## 3. Technology Stack

### Primary language

Rust.

Target the latest stable Rust toolchain.

### Protocol

Model Context Protocol (MCP).

Investigate the current official MCP specification and Rust SDK before implementation.

Use the official Rust SDK where appropriate rather than implementing the protocol manually.

### Initial transport

**stdio** is the initial required transport.

Requirements:

- Correct MCP initialization and lifecycle.
- JSON-RPC communication through standard input/output.
- No diagnostic or application logging on stdout.
- Structured logging through stderr.
- Graceful shutdown.
- Correct handling of malformed requests and protocol errors.

Additional transports may be considered later, but must not complicate the initial implementation.

### Dependencies

Prefer a small and maintainable dependency set.

Investigate:

- MCP Rust SDK.
- Tokio for asynchronous execution where needed.
- Serde and serde_json.
- Tracing for structured logging.
- Thiserror or an equivalent explicit error-handling approach.

Do not add dependencies without establishing their necessity.

### Distribution

Plan for:

- Cargo-based development.
- Release binaries.
- Cross-platform builds.
- Integration with MCP client configurations.
- Future packaging through Cargo distribution mechanisms where appropriate.

Initial platform priority: Linux.

Maintain portability for macOS and Windows.

---

## 4. System Architecture

Implement a modular architecture.

Suggested initial structure:

```text
strudel-mcp-server/
├── AGENTS.md
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── CHANGELOG.md
├── rust-toolchain.toml
│
├── crates/
│   ├── strudel-mcp/
│   │   ├── Cargo.toml
│   │   └── src/
│   │
│   ├── strudel-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │
│   └── strudel-integrations/
│       ├── Cargo.toml
│       └── src/
│
├── tests/
│   ├── protocol/
│   ├── tools/
│   ├── resources/
│   └── integration/
│
├── docs/
│   ├── architecture/
│   ├── integrations/
│   ├── protocol/
│   └── development/
│
└── examples/
    ├── mcp-client/
    └── requests/
```

This is a proposed starting structure, not a requirement to create empty modules for every future capability.

Keep the workspace as simple as possible. Consolidate crates when separation does not provide meaningful architectural value.

### Component responsibilities

**strudel-core**

Contains MCP-independent application functionality:

- Domain types.
- Request and response models.
- Shared error types.
- Validation interfaces.
- Service interfaces.
- Integration contracts.

**strudel-integrations**

Provides adapters to external Strudel tooling:

- Atlas integration.
- LSP integration.
- Tree-sitter integration.
- Mini-notation integration.
- Formatter integration.

Integrations should be independently testable and replaceable.

**strudel-mcp**

Contains the MCP server:

- Tool registration.
- Resource registration.
- Prompt registration.
- Protocol handlers.
- Transport initialization.
- Server lifecycle.

---

## 5. MCP Capabilities

The server should expose three categories of functionality:

1. Tools.
2. Resources.
3. Prompts.

All three should be considered first-class parts of the architecture.

### 5.1 Tools

Tools represent operations that AI agents can execute.

Initial planned tools:

| Tool | Responsibility |
|---|---|
| `strudel_lookup` | Search Strudel documentation and API references |
| `strudel_explain` | Explain Strudel expressions and concepts |
| `strudel_inspect` | Inspect an expression and return structured information |
| `strudel_parse` | Parse Strudel JavaScript |
| `strudel_parse_mini` | Parse mini-notation |
| `strudel_validate` | Validate Strudel expressions |
| `strudel_diagnostics` | Return diagnostics and potential issues |
| `strudel_format` | Format Strudel source |
| `strudel_find_examples` | Search relevant examples |
| `strudel_pattern_structure` | Return structured pattern representations |
| `strudel_api_metadata` | Retrieve API metadata |

Do not implement every tool immediately.

Start with a small, coherent subset and establish reusable contracts before expanding.

### 5.2 Tool design requirements

Every tool must have:

- A clear and narrowly defined responsibility.
- Explicit input schemas.
- Explicit output schemas.
- Documented error conditions.
- Predictable behavior.
- Appropriate validation.
- Descriptive documentation.

Prefer structured JSON responses over unstructured text.

Where relevant, distinguish:

- Successful execution.
- Invalid input.
- Invalid Strudel syntax.
- Unsupported functionality.
- Integration failure.
- Internal server errors.

Never silently convert an error into a successful response.

Avoid returning excessively large documentation payloads when targeted results are sufficient.

### 5.3 Resources

Resources expose reusable Strudel knowledge.

Initial resource namespace:

```text
strudel://atlas/api
strudel://atlas/synths
strudel://atlas/samples
strudel://atlas/effects
strudel://atlas/mini-notation
strudel://atlas/patterns
strudel://atlas/guides
```

Investigate the actual Atlas data model before defining the final resource hierarchy.

Requirements:

- Stable resource identifiers.
- Consistent serialization.
- Appropriate metadata.
- Searchable documentation.
- Efficient retrieval.
- Clear distinction between static and dynamic resources.

Avoid duplicating Atlas content inside the MCP repository.

### 5.4 Prompts

Prompts provide reusable workflows for AI agents.

Initial planned prompts:

- `explain_strudel_code`
- `debug_strudel_pattern`
- `create_strudel_pattern`
- `optimize_strudel_expression`
- `translate_musical_idea`
- `explore_mini_notation`

Prompts should encourage agents to use the available tools rather than relying exclusively on their pretrained knowledge.

Keep prompt templates concise, deterministic and grounded in available tooling.

---

## 6. Strudel Language Understanding

Language understanding is a fundamental differentiator of this project.

The MCP server must expose actual Strudel language intelligence rather than merely forwarding source code to an LLM.

### 6.1 JavaScript and Strudel

Investigate:

- JavaScript syntax parsing.
- Strudel-specific functions.
- Pattern construction.
- Method chaining.
- Function arguments.
- Parameter metadata.
- Semantic relationships.
- Expression structure.

Distinguish standard JavaScript functionality from Strudel-specific semantics.

### 6.2 Mini-notation

Mini-notation deserves special attention.

Investigate and support:

- Sequences.
- Subdivision.
- Multiplication and repetition.
- Alternation.
- Grouping.
- Polymetric structures.
- Euclidean rhythms.
- Probability.
- Sample selection.
- Transformations.
- Nested structures.
- Timing and event relationships.

The server should eventually expose machine-readable representations of mini-notation.

Avoid treating mini-notation as ordinary text or attempting to reconstruct its structure through regular expressions.

Reuse the existing parser where possible.

### 6.3 Structured inspection

The inspection system should progressively support:

- AST representation.
- Pattern structure.
- Function calls.
- Parameter information.
- Mini-notation trees.
- Diagnostics.
- Documentation references.
- Relevant examples.

Use a consistent internal representation that can be shared across MCP tools.

---

## 7. Neovim Integration

The MCP server must remain independent of `strdl-nvim`.

The Neovim plugin already has an appropriate language integration mechanism through the Strudel LSP.

Do not turn the Neovim plugin into an MCP client simply to access language functionality already provided by the LSP.

### Future integration opportunities

Investigate optional AI-assisted workflows:

1. Inspect selected expressions through MCP.
2. Retrieve Atlas documentation.
3. Explain the current expression.
4. Suggest pattern modifications.
5. Retrieve structured diagnostics.
6. Present AI-assisted inspection results in the Neovim Inspector.

### Live editor context bridge

Consider a future optional integration allowing AI agents to access:

- Active buffer.
- Current cursor position.
- Visual selection.
- Unsaved source.
- Relevant diagnostics.

Investigate the best architecture before implementation.

Potential mechanisms include:

- A local context service.
- A dedicated editor-side integration.
- An MCP server extension with a local context provider.

Do not make live Neovim integration a prerequisite for the first release.

---

## 8. OpenCode and AI Client Compatibility

OpenCode is an important development and testing client.

The server should be usable through a standard MCP configuration.

Provide documented configuration examples for OpenCode and other compatible clients.

Do not introduce OpenCode-specific assumptions into the server implementation.

AI clients should be able to:

- Discover available tools.
- Read relevant resources.
- Execute operations.
- Understand structured responses.
- Handle errors predictably.

Test actual client compatibility rather than assuming protocol compliance guarantees equivalent behavior across clients.

---

## 9. Security and Reliability

The initial implementation should be conservative.

Requirements:

- No arbitrary shell execution.
- No implicit execution of user-supplied code.
- No unnecessary filesystem access.
- No unexpected network requests.
- Validate all external input.
- Apply sensible payload and resource limits.
- Avoid exposing environment variables or sensitive information.
- Handle malformed requests safely.
- Keep stdio protocol output clean.

### Code execution

Strudel code inspection must not require executing arbitrary JavaScript.

If runtime evaluation is considered in the future, treat it as a separate subsystem with explicit isolation and security requirements.

Never assume parsing or validating code makes it safe to execute.

---

## 10. Testing Strategy

Testing is mandatory throughout development.

### Unit tests

Cover:

- Domain models.
- Serialization.
- Validation.
- Error handling.
- Integration adapters.
- Tool request processing.

### Protocol tests

Verify:

- MCP initialization.
- Capability discovery.
- Tool discovery.
- Tool invocation.
- Resource discovery and reading.
- Prompt discovery and retrieval.
- Error responses.
- Shutdown behavior.

### Integration tests

Test actual interactions with available Strudel components.

Use fixtures and mocks when external dependencies are unavailable, but clearly distinguish mocked tests from real integration tests.

### Compatibility tests

Test with actual MCP clients where practical.

### Performance

Measure:

- Startup latency.
- Request latency.
- Documentation retrieval.
- Parsing operations.
- Memory usage.
- Behavior under repeated requests.

Avoid premature optimization.

Establish benchmarks before making performance claims.

---

## 11. Development Phases

Follow these phases in order, while allowing justified adjustments based on investigation findings.

### Phase 0 — Ecosystem investigation

Before substantial implementation:

1. Investigate `strudel-atlas`.
2. Investigate `strudel-lsp-server`.
3. Investigate `tree-sitter-strudel`.
4. Investigate the existing mini-notation parser.
5. Investigate the formatter.
6. Identify existing APIs and integration possibilities.
7. Identify gaps.
8. Propose the shared intelligence architecture.

Document:

- Existing capabilities.
- Available interfaces.
- Integration constraints.
- Dependency options.
- Missing functionality.
- Architectural recommendations.

Do not assume these projects are installed locally. Identify available repositories, published packages and their actual versions.

Do not modify external projects as part of this phase.

### Phase 1 — Architecture and contracts

Establish:

- Workspace structure.
- Domain models.
- Error model.
- Integration interfaces.
- MCP tool schemas.
- Resource namespace.
- Configuration model.
- Testing infrastructure.

Produce an architecture document before substantial implementation.

### Phase 2 — Minimal MCP server

Implement:

- MCP initialization.
- stdio transport.
- Server lifecycle.
- Tool discovery.
- One functional documentation lookup tool.
- One functional inspection or validation tool, depending on integration readiness.
- Structured errors.
- Integration tests.

The result must be a working MCP server, not just a collection of protocol stubs.

### Phase 3 — Language intelligence

Integrate the available Strudel components.

Implement the remaining core tools incrementally.

Prioritize:

1. Lookup.
2. Inspection.
3. Mini-notation parsing.
4. Validation.
5. Diagnostics.
6. Examples.
7. Formatting.

### Phase 4 — Atlas integration

Expose the Strudel Atlas knowledge base through resources and search tools.

Ensure the server uses the authoritative Atlas content rather than maintaining a parallel documentation database.

### Phase 5 — AI workflows

Implement and test the prompt library.

Evaluate actual agent behavior using representative Strudel tasks.

### Phase 6 — Distribution and stabilization

Implement:

- Release builds.
- Cross-platform compatibility.
- Installation instructions.
- MCP client configuration examples.
- Versioning.
- Changelog.
- Complete documentation.

### Phase 7 — Advanced integrations

Investigate:

- Neovim live context.
- Runtime integration.
- AI-assisted composition.
- Advanced pattern analysis.
- Musical intent interpretation.

These are future capabilities and must not delay the initial stable release.

---

## 12. Documentation Requirements

Maintain documentation as the project develops.

Required documents:

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── component-boundaries.md
│   └── shared-intelligence-api.md
│
├── integrations/
│   ├── strudel-atlas.md
│   ├── strudel-lsp.md
│   ├── tree-sitter.md
│   └── mini-notation.md
│
├── protocol/
│   ├── tools.md
│   ├── resources.md
│   ├── prompts.md
│   └── schemas.md
│
└── development/
    ├── setup.md
    ├── testing.md
    └── release.md
```

Do not create empty documents simply to satisfy this proposed structure.

Documentation should reflect implemented and verified functionality.

Clearly distinguish implemented features from planned functionality.

---

## 13. Initial Agent Assignment

When first entering this repository, do not immediately begin implementing the entire server.

Your first assignment is to establish a technically sound project foundation.

Execute the following:

1. Inspect the repository and its existing contents.
2. Identify available Rust tooling and the development environment.
3. Investigate the existing Strudel ecosystem and integration opportunities.
4. Evaluate current MCP Rust SDK options and the applicable specification.
5. Identify the smallest viable architecture.
6. Propose the initial workspace and dependency structure.
7. Define the first tool schemas.
8. Establish a testing strategy.
9. Produce the architecture and integration investigation documents.
10. Present a concrete implementation roadmap.

After completing the investigation, report:

- What already exists and can be reused.
- What needs to be implemented.
- What dependencies are recommended.
- What architectural decisions remain unresolved.
- What the first implementation milestone should contain.

Do not silently make major architectural decisions based on assumptions.

Once the investigation is complete, proceed with the first implementation milestone when the architecture is sufficiently established.

---

## 14. Definition of Success

The initial project is successful when:

- It builds as a standalone Rust application.
- It implements the MCP protocol correctly.
- It communicates over stdio.
- It can be discovered and used by OpenCode.
- It exposes functional Strudel intelligence tools.
- It can retrieve authoritative Strudel documentation.
- It provides structured outputs.
- It does not duplicate existing language tooling unnecessarily.
- It has meaningful automated tests.
- It has clear setup and usage documentation.

The long-term objective is to make the server a reusable AI interface to the Strudel ecosystem, not simply a documentation MCP server.

**Final architectural principle:**

Build one coherent Strudel intelligence ecosystem with multiple interfaces.

Neovim, LSP, MCP and future integrations should share the same underlying understanding of Strudel while remaining independently usable.
