//! MCP tool handlers for the reachable tool surface.

use std::sync::Arc;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::wrapper::Parameters,
    model::{
        CallToolResult, ContentBlock, Implementation, ListResourceTemplatesResult,
        ListResourcesResult, PaginatedRequestParams, PromptMessage, ReadResourceRequestParams,
        ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ResourceTemplate,
        Role, ServerCapabilities, ServerConfig,
    },
    prompt, prompt_handler, prompt_router,
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use std::collections::BTreeMap;

use serde_json::{Value, json};
use strudel_core::{
    AnalysisRequest, DocQuery, DocumentationSource, FormatRequest, Formatter, IntegrationError,
    LanguageAnalyzer, MetadataRequest, MiniOutcome, MiniRequest, ParseRequest, PatternRunRequest,
    PatternRuntime, ResourceProvider, SessionContext, SessionContextProvider, StructuredNode,
    SyntaxParser,
};
use strudel_integrations::Limits;

use crate::prompts::{CodeArgs, IdeaArgs, NotationArgs};

const SESSION_RESOURCES: &[(&str, &str, &str)] = &[
    (
        "strudel://session/buffer",
        "Live buffer context",
        "Bounded active document URI, cursor and pattern excerpt from the editor",
    ),
    (
        "strudel://session/selection",
        "Live selection context",
        "Bounded visual selection range and pattern excerpt from the editor",
    ),
    (
        "strudel://session/diagnostics",
        "Live diagnostics context",
        "Bounded diagnostics copied from the editor snapshot",
    ),
];

#[derive(Clone)]
pub struct StrudelServer {
    docs: Arc<dyn DocumentationSource>,
    syntax: Arc<dyn SyntaxParser>,
    analyzer: Arc<dyn LanguageAnalyzer>,
    formatter: Arc<dyn Formatter>,
    resources: Arc<dyn ResourceProvider>,
    context: Arc<dyn SessionContextProvider>,
    runtime: Arc<dyn PatternRuntime>,
    limits: Limits,
}

impl StrudelServer {
    fn check_query(&self, query: &DocQuery) -> Result<(), McpError> {
        query
            .validate(self.limits.max_search_limit)
            .map_err(|error| McpError::invalid_params(error.to_string(), None))
    }

    fn check_source(&self, source: &str) -> Result<(), McpError> {
        if source.is_empty() || source.len() > self.limits.max_source_bytes {
            return Err(McpError::invalid_params(
                format!("source must be 1..={} bytes", self.limits.max_source_bytes),
                None,
            ));
        }
        Ok(())
    }

    fn check_format(&self, request: &FormatRequest) -> Result<(), McpError> {
        self.check_source(&request.source)?;
        if let Some(range) = request.range {
            range
                .validate(request.source.encode_utf16().count())
                .map_err(|error| McpError::invalid_params(error.to_string(), None))?;
        }
        Ok(())
    }

    fn check_analysis(&self, request: &AnalysisRequest) -> Result<(), McpError> {
        self.check_source(&request.source)?;
        if request.uri.trim().is_empty() {
            return Err(McpError::invalid_params(
                "uri must not be empty; use a document URI such as file:///pattern.strdl",
                None,
            ));
        }
        if !request.uri.contains("://") {
            return Err(McpError::invalid_params(
                format!(
                    "uri must be an absolute URI such as file:///pattern.strdl, got {:?}",
                    request.uri
                ),
                None,
            ));
        }
        if request.version < 0 {
            return Err(McpError::invalid_params(
                format!("version must be non-negative, got {}", request.version),
                None,
            ));
        }
        Ok(())
    }
}

#[prompt_router]
impl StrudelServer {
    // Eight explicit, typed dependencies; a wrapper struct would add
    // indirection without improving clarity at the two construction sites.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        docs: Arc<dyn DocumentationSource>,
        syntax: Arc<dyn SyntaxParser>,
        analyzer: Arc<dyn LanguageAnalyzer>,
        formatter: Arc<dyn Formatter>,
        resources: Arc<dyn ResourceProvider>,
        context: Arc<dyn SessionContextProvider>,
        runtime: Arc<dyn PatternRuntime>,
        limits: Limits,
    ) -> Self {
        Self {
            docs,
            syntax,
            analyzer,
            formatter,
            resources,
            context,
            runtime,
            limits,
        }
    }

    #[prompt(
        name = "explain_strudel_code",
        description = "Explain Strudel source using inspection and Atlas lookup"
    )]
    async fn explain_strudel_code(
        &self,
        Parameters(args): Parameters<CodeArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::explain_code(&args),
        )]
    }

    #[prompt(
        name = "debug_strudel_pattern",
        description = "Debug a pattern from structured diagnostics"
    )]
    async fn debug_strudel_pattern(
        &self,
        Parameters(args): Parameters<CodeArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::debug_pattern(&args),
        )]
    }

    #[prompt(
        name = "create_strudel_pattern",
        description = "Create a pattern grounded in Atlas documentation"
    )]
    async fn create_strudel_pattern(
        &self,
        Parameters(args): Parameters<IdeaArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::create_pattern(&args),
        )]
    }

    #[prompt(
        name = "optimize_strudel_expression",
        description = "Refine an expression without executing it"
    )]
    async fn optimize_strudel_expression(
        &self,
        Parameters(args): Parameters<CodeArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::optimize_expression(&args),
        )]
    }

    #[prompt(
        name = "translate_musical_idea",
        description = "Translate a musical idea into validated Strudel"
    )]
    async fn translate_musical_idea(
        &self,
        Parameters(args): Parameters<IdeaArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::translate_idea(&args),
        )]
    }

    #[prompt(
        name = "explore_mini_notation",
        description = "Explore mini-notation structure and operator meanings"
    )]
    async fn explore_mini_notation(
        &self,
        Parameters(args): Parameters<NotationArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::explore_mini_notation(&args),
        )]
    }

    #[prompt(
        name = "evolve_live_pattern",
        description = "Propose a small, validated evolution of a live Strudel pattern"
    )]
    async fn evolve_live_pattern(
        &self,
        Parameters(args): Parameters<CodeArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::evolve_live_pattern(&args),
        )]
    }

    #[prompt(
        name = "explain_guide_concept",
        description = "Explain an official Strudel guide topic with provenance"
    )]
    async fn explain_guide_concept(
        &self,
        Parameters(args): Parameters<IdeaArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::explain_guide_concept(&args),
        )]
    }

    #[prompt(
        name = "diagnose_live_context",
        description = "Use opt-in live editor context to diagnose or refine a pattern"
    )]
    async fn diagnose_live_context(
        &self,
        Parameters(args): Parameters<IdeaArgs>,
    ) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            crate::prompts::diagnose_live_context(&args),
        )]
    }
}

#[tool_router]
impl StrudelServer {
    #[tool(description = "Search authoritative Strudel documentation and API references")]
    async fn strudel_lookup(
        &self,
        Parameters(query): Parameters<DocQuery>,
    ) -> Result<CallToolResult, McpError> {
        self.check_query(&query)?;
        match self.docs.search(&query).await {
            Ok(hits) => {
                let returned = hits.len();
                let response = json!({
                    "query": query.query,
                    "results": hits,
                    "returned": returned,
                    "source": "strudel-atlas",
                    "dataset_version": self.docs.dataset_version().unwrap_or("unknown"),
                });
                Ok(CallToolResult::structured(response))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Parse Strudel source into a structured syntax tree with diagnostics")]
    async fn strudel_inspect(
        &self,
        Parameters(request): Parameters<ParseRequest>,
    ) -> Result<CallToolResult, McpError> {
        request
            .validate(self.limits.max_source_bytes, self.limits.max_nodes)
            .map_err(|error| McpError::invalid_params(error.to_string(), None))?;
        match self.syntax.parse(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Parse mini-notation into a syntax-only structural CST")]
    async fn strudel_parse_mini(
        &self,
        Parameters(request): Parameters<MiniRequest>,
    ) -> Result<CallToolResult, McpError> {
        request
            .validate(self.limits.max_source_bytes, self.limits.max_nodes)
            .map_err(|error| McpError::invalid_params(error.to_string(), None))?;
        match self.syntax.parse_mini(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Summarize mini-notation syntax structure without evaluating it")]
    async fn strudel_pattern_structure(
        &self,
        Parameters(request): Parameters<MiniRequest>,
    ) -> Result<CallToolResult, McpError> {
        request
            .validate(self.limits.max_source_bytes, self.limits.max_nodes)
            .map_err(|error| McpError::invalid_params(error.to_string(), None))?;
        match self.syntax.parse_mini(&request).await {
            Ok(outcome) => {
                let mut value = pattern_structure(&outcome);
                if request.include_docs {
                    let mut docs = Vec::new();
                    for (kind, id) in OPERATOR_DOCS {
                        if value["node_counts"].get(kind).is_none() {
                            continue;
                        }
                        match self.docs.get(id).await {
                            Ok(Some(entry)) => docs.push(json!({
                                "node_kind": kind,
                                "doc_id": entry.id,
                                "name": entry.name,
                                "symbol": entry.details.get("symbol"),
                                "semantics": entry.details.get("semantics"),
                                "verification": entry.verification,
                                "sources": entry.sources,
                            })),
                            Ok(None) => {
                                return Err(McpError::internal_error(
                                    format!("missing Atlas operator document: {id}"),
                                    None,
                                ));
                            }
                            Err(error) => return map_error(error),
                        }
                    }
                    value["operator_docs"] = json!(docs);
                }
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Find Strudel code examples from authoritative Atlas data")]
    async fn strudel_find_examples(
        &self,
        Parameters(query): Parameters<DocQuery>,
    ) -> Result<CallToolResult, McpError> {
        self.check_query(&query)?;
        match self.docs.find_examples(&query).await {
            Ok(examples) => {
                let returned = examples.len();
                Ok(CallToolResult::structured(json!({
                    "query": query.query,
                    "results": examples,
                    "returned": returned,
                    "source": "strudel-atlas",
                    "dataset_version": self.docs.dataset_version().unwrap_or("unknown"),
                })))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Get full Atlas metadata for one entity ID or alias")]
    async fn strudel_api_metadata(
        &self,
        Parameters(request): Parameters<MetadataRequest>,
    ) -> Result<CallToolResult, McpError> {
        request
            .validate()
            .map_err(|error| McpError::invalid_params(error.to_string(), None))?;
        match self.docs.get(&request.id).await {
            Ok(Some(entry)) => Ok(CallToolResult::structured(json!({
                "source": "strudel-atlas",
                "dataset_version": self.docs.dataset_version().unwrap_or("unknown"),
                "entry": entry,
            }))),
            Ok(None) => Err(McpError::invalid_params(
                format!("unknown Atlas entity id or alias: {}", request.id),
                None,
            )),
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Validate Strudel source and return structured diagnostics")]
    async fn strudel_validate(
        &self,
        Parameters(request): Parameters<AnalysisRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_analysis(&request)?;
        match self.analyzer.diagnostics(&request).await {
            Ok(diagnostics) => {
                let valid = diagnostics
                    .iter()
                    .all(|item| item.severity != strudel_core::Severity::Error);
                Ok(CallToolResult::structured(json!({
                    "valid": valid,
                    "diagnostics": diagnostics,
                })))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Return diagnostics for Strudel source without a pass/fail verdict")]
    async fn strudel_diagnostics(
        &self,
        Parameters(request): Parameters<AnalysisRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_analysis(&request)?;
        match self.analyzer.diagnostics(&request).await {
            Ok(diagnostics) => Ok(CallToolResult::structured(
                json!({"diagnostics": diagnostics}),
            )),
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Get bounded position-aware completions from the Strudel language server")]
    async fn strudel_complete(
        &self,
        Parameters(request): Parameters<AnalysisRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_analysis(&request)?;
        match self.analyzer.complete(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Get a bounded document symbol outline from the Strudel language server")]
    async fn strudel_symbols(
        &self,
        Parameters(request): Parameters<AnalysisRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_analysis(&request)?;
        match self.analyzer.document_symbols(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Get bounded code action summaries without applying edits")]
    async fn strudel_code_actions(
        &self,
        Parameters(request): Parameters<AnalysisRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_analysis(&request)?;
        match self.analyzer.code_actions(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Evaluate muted Strudel source and return bounded pattern events")]
    async fn strudel_pattern_events(
        &self,
        Parameters(request): Parameters<PatternRunRequest>,
    ) -> Result<CallToolResult, McpError> {
        request
            .validate(self.limits.max_source_bytes)
            .map_err(|error| McpError::invalid_params(error.to_string(), None))?;
        match self.runtime.run(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }

    #[tool(
        description = "Explain a Strudel expression at a UTF-16 position using the language server"
    )]
    async fn strudel_explain(
        &self,
        Parameters(request): Parameters<AnalysisRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_analysis(&request)?;
        match self.analyzer.explain(&request).await {
            Ok(explanations) => Ok(CallToolResult::structured(
                json!({"explanations": explanations}),
            )),
            Err(error) => map_error(error),
        }
    }

    #[tool(description = "Format Strudel source with strudel-formatter")]
    async fn strudel_format(
        &self,
        Parameters(request): Parameters<FormatRequest>,
    ) -> Result<CallToolResult, McpError> {
        self.check_format(&request)?;
        match self.formatter.format(&request).await {
            Ok(outcome) => {
                let value = serde_json::to_value(outcome)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            Err(error) => map_error(error),
        }
    }
}

#[tool_handler]
#[prompt_handler]
impl ServerHandler for StrudelServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new("strudel", "0.1.0"))
        .with_instructions(
            "Use strudel_lookup for reference data, strudel_inspect for structural source analysis, and the validate/diagnostics/explain/format tools for language work. Atlas reference data is also available through strudel://atlas resources.",
        )
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let mut resources: Vec<Resource> = self
            .resources
            .list()
            .await
            .into_iter()
            .map(|descriptor| {
                Resource::new(descriptor.uri, descriptor.name)
                    .with_description(descriptor.description.unwrap_or_default())
                    .with_mime_type(
                        descriptor
                            .mime_type
                            .unwrap_or_else(|| "application/json".to_owned()),
                    )
            })
            .collect();
        for (uri, name, description) in SESSION_RESOURCES {
            resources.push(
                Resource::new((*uri).to_owned(), (*name).to_owned())
                    .with_description((*description).to_owned())
                    .with_mime_type("application/json"),
            );
        }
        Ok(ListResourcesResult::with_all_items(resources))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let text = if SESSION_RESOURCES
            .iter()
            .any(|(uri, _, _)| *uri == request.uri)
        {
            let snapshot = self.context.read().await.map_err(|error| {
                McpError::internal_error(
                    format!("{error} (set STRUDEL_MCP_CONTEXT_FILE and enable editor.mcp.context)"),
                    None,
                )
            })?;
            session_resource(&request.uri, &snapshot).to_string()
        } else {
            match self.resources.read(&request.uri).await {
                Ok(Some(body)) => body.text,
                Ok(None) => {
                    return Err(McpError::resource_not_found(
                        "resource_not_found",
                        Some(json!({"uri": request.uri})),
                    ));
                }
                Err(error) => return Err(McpError::internal_error(error.to_string(), None)),
            }
        };
        Ok(ReadResourceResponse::Complete(ReadResourceResult::new(
            vec![ResourceContents::text(text, &request.uri).with_mime_type("application/json")],
        )))
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(ListResourceTemplatesResult::with_all_items(vec![
            ResourceTemplate::new("strudel://atlas/entities/{id}", "atlas-entity")
                .with_description("A canonical Atlas entity by ID or alias")
                .with_mime_type("application/json"),
        ]))
    }
}

fn map_error(error: IntegrationError) -> Result<CallToolResult, McpError> {
    match error {
        IntegrationError::InvalidInput(message) => Err(McpError::invalid_params(message, None)),
        other => {
            let value = error_value(&other);
            let text = value.to_string();
            let mut result = CallToolResult::error(vec![ContentBlock::text(text)]);
            result.structured_content = Some(value);
            Ok(result)
        }
    }
}

/// Project an allow-listed context snapshot into one bounded session resource.
fn session_resource(uri: &str, context: &SessionContext) -> Value {
    let common = json!({
        "uri": context.uri,
        "version": context.version,
        "language_id": context.language_id,
        "captured_at_ms": context.captured_at_ms,
        "source": "editor-context",
    });
    match uri {
        "strudel://session/buffer" => json!({
            "uri": common["uri"],
            "version": common["version"],
            "language_id": common["language_id"],
            "cursor": context.cursor,
            "pattern_excerpt": context.pattern_excerpt,
            "captured_at_ms": common["captured_at_ms"],
            "resource": uri,
        }),
        "strudel://session/selection" => json!({
            "uri": common["uri"],
            "version": common["version"],
            "selection": context.selection,
            "pattern_excerpt": context.pattern_excerpt,
            "captured_at_ms": common["captured_at_ms"],
            "resource": uri,
        }),
        "strudel://session/diagnostics" => json!({
            "uri": common["uri"],
            "version": common["version"],
            "diagnostics": context.diagnostics,
            "captured_at_ms": common["captured_at_ms"],
            "resource": uri,
        }),
        _ => common,
    }
}

/// Condensed, syntax-only structural summary of a mini-notation parse.
///
/// Counts tree-sitter CST nodes; it never evaluates timing, pitch or samples.
fn pattern_structure(outcome: &MiniOutcome) -> Value {
    fn visit(
        node: &StructuredNode,
        depth: usize,
        counts: &mut BTreeMap<String, usize>,
        max: &mut usize,
    ) {
        *counts.entry(node.kind.clone()).or_insert(0) += 1;
        *max = (*max).max(depth);
        for child in &node.children {
            visit(child, depth + 1, counts, max);
        }
    }
    let mut node_counts = BTreeMap::new();
    let mut max_depth = 0;
    for pattern in &outcome.patterns {
        visit(pattern, 1, &mut node_counts, &mut max_depth);
    }
    let count = |kind: &str| node_counts.get(kind).copied().unwrap_or(0);
    json!({
        "source": outcome.source,
        "syntax_only": true,
        "grammar_version": outcome.grammar_version,
        "step_count": count("mini_step"),
        "rest_count": count("mini_rest"),
        "has_polymeter": count("mini_polymeter") > 0,
        "has_euclidean": count("mini_euclidean") > 0,
        "has_choice": count("mini_choice") > 0,
        "has_stack": count("mini_stack") > 0,
        "has_subsequence": count("mini_subsequence") > 0,
        "max_depth": max_depth,
        "node_counts": node_counts,
        "semantic_limits": SEMANTIC_LIMITS,
        "diagnostics": outcome.diagnostics,
        "truncated": outcome.truncated,
    })
}

/// Explicit non-goals surfaced in every structural summary (Tier 4 B2).
const SEMANTIC_LIMITS: &[&str] = &[
    "syntax-only: no pitch or note identity is inferred",
    "syntax-only: no timing, duration or event order is computed",
    "no sample identity is inferred for dynamic or unknown step names",
    "no Strudel code is executed or auditioned",
];

/// Static cross-reference between tree-sitter `mini_*` node kinds and
/// authoritative Atlas `mini_notation_operator` entity IDs.
///
/// This is a documentation mapping, not a competing parser or evaluator.
/// Atlas 0.2.1 populates `parser_mappings` on all 17 `operator.mini.*`
/// records (A-13); this table covers those node kinds for `include_docs`.
const OPERATOR_DOCS: &[(&str, &str)] = &[
    ("mini_slow_sequence", "operator.mini.alternate"),
    ("mini_fast", "operator.mini.multiplication"),
    ("mini_slow", "operator.mini.division"),
    ("mini_weight", "operator.mini.elongation"),
    ("mini_euclidean", "operator.mini.euclidean"),
    ("mini_stack", "operator.mini.parallel"),
    ("mini_polymeter", "operator.mini.polymeter"),
    ("mini_range", "operator.mini.range"),
    ("mini_replicate", "operator.mini.replication"),
    ("mini_rest", "operator.mini.rest"),
    ("mini_sequence", "operator.mini.sequence"),
    ("mini_subsequence", "operator.mini.grouping"),
    ("mini_degrade", "operator.mini.degrade"),
    ("mini_tail", "operator.mini.tail"),
    ("mini_feet", "operator.mini.feet"),
    ("mini_choice", "operator.mini.alternation"),
    ("mini_step", "operator.mini.step-marker"),
];

fn error_value(error: &IntegrationError) -> Value {
    match error {
        IntegrationError::InvalidInput(message) => {
            json!({"code": "invalid_input", "message": message})
        }
        IntegrationError::InvalidSyntax(diagnostics) => {
            json!({"code": "invalid_syntax", "diagnostics": diagnostics})
        }
        IntegrationError::Unsupported { capability, reason } => {
            json!({"code": "unsupported", "capability": capability, "reason": reason})
        }
        IntegrationError::BackendUnavailable { backend, reason } => {
            json!({"code": "backend_unavailable", "backend": backend, "reason": reason})
        }
        IntegrationError::BackendFailed { backend, reason } => {
            json!({"code": "backend_failed", "backend": backend, "reason": reason})
        }
        IntegrationError::Internal(message) => {
            json!({"code": "internal_error", "message": message})
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rmcp::handler::server::wrapper::Parameters;
    use serde_json::json;
    use strudel_core::{
        AnalysisRequest, BoxFuture, ContextLocation, DocQuery, FormatRequest, IntegrationError,
        MetadataRequest, MiniRequest, ParseRequest, PatternRunRequest, SessionContext,
        SessionContextProvider,
    };
    use strudel_integrations::{
        AtlasAdapter, Limits, TreeSitterParser, UnavailableFormatter, UnavailableLanguageAnalyzer,
        UnavailablePatternRuntime, UnavailableSessionContext,
    };

    use super::session_resource;

    use super::StrudelServer;

    fn server() -> StrudelServer {
        let limits = Limits::default();
        let atlas = Arc::new(AtlasAdapter::new(limits.clone()).expect("load atlas"));
        StrudelServer::new(
            atlas.clone(),
            Arc::new(TreeSitterParser::new(limits.clone())),
            Arc::new(UnavailableLanguageAnalyzer::new("test stub")),
            Arc::new(UnavailableFormatter::new("test stub")),
            atlas,
            Arc::new(UnavailableSessionContext::new("context disabled")),
            Arc::new(UnavailablePatternRuntime::new("runtime disabled")),
            limits,
        )
    }

    fn server_with_context(context: SessionContext) -> StrudelServer {
        let limits = Limits::default();
        let atlas = Arc::new(AtlasAdapter::new(limits.clone()).expect("load atlas"));
        struct StaticContext(SessionContext);
        impl SessionContextProvider for StaticContext {
            fn read<'a>(&'a self) -> BoxFuture<'a, Result<SessionContext, IntegrationError>> {
                let value = self.0.clone();
                Box::pin(async move { Ok(value) })
            }
        }
        StrudelServer::new(
            atlas.clone(),
            Arc::new(TreeSitterParser::new(limits.clone())),
            Arc::new(UnavailableLanguageAnalyzer::new("test stub")),
            Arc::new(UnavailableFormatter::new("test stub")),
            atlas,
            Arc::new(StaticContext(context)),
            Arc::new(UnavailablePatternRuntime::new("runtime disabled")),
            limits,
        )
    }

    #[test]
    fn session_resources_project_only_allow_listed_fields() {
        let context = SessionContext {
            uri: "file:///live.strdl".to_owned(),
            version: 3,
            language_id: "strudel".to_owned(),
            cursor: ContextLocation {
                line: 1,
                utf16_column: 4,
            },
            selection: None,
            pattern_excerpt: "s(\"bd sd\")".to_owned(),
            diagnostics: Vec::new(),
            captured_at_ms: 1234,
        };
        let buffer = session_resource("strudel://session/buffer", &context);
        assert_eq!(buffer["cursor"]["line"], 1);
        assert_eq!(buffer["pattern_excerpt"], "s(\"bd sd\")");
        assert!(buffer.get("diagnostics").is_none());
        let diagnostics = session_resource("strudel://session/diagnostics", &context);
        assert_eq!(diagnostics["uri"], "file:///live.strdl");
        assert!(diagnostics["diagnostics"].as_array().is_some());
        assert!(diagnostics.get("pattern_excerpt").is_none());
    }

    #[tokio::test]
    async fn context_provider_is_wired_into_the_server() {
        let context = SessionContext {
            uri: "file:///live.strdl".to_owned(),
            version: 2,
            language_id: "strudel".to_owned(),
            cursor: ContextLocation {
                line: 0,
                utf16_column: 0,
            },
            selection: None,
            pattern_excerpt: "note(\"c3\")".to_owned(),
            diagnostics: Vec::new(),
            captured_at_ms: 1,
        };
        assert_eq!(
            server_with_context(context.clone())
                .context
                .read()
                .await
                .expect("context available"),
            context
        );
        let error = server().context.read().await.expect_err("context disabled");
        assert!(matches!(error, IntegrationError::BackendUnavailable { .. }));
    }

    #[tokio::test]
    async fn lookup_returns_structured_results() {
        let result = server()
            .strudel_lookup(Parameters(DocQuery {
                query: "jux".to_owned(),
                limit: 10,
                entity_type: None,
                category: None,
                package: None,
                tag: None,
            }))
            .await
            .expect("lookup succeeds");
        assert_eq!(result.is_error, Some(false));
        let value = result.structured_content.expect("structured content");
        assert_eq!(value["source"], "strudel-atlas");
        assert!(!value["results"].as_array().expect("array").is_empty());
    }

    #[tokio::test]
    async fn lookup_rejects_empty_query_as_protocol_error() {
        let error = server()
            .strudel_lookup(Parameters(DocQuery {
                query: String::new(),
                limit: 10,
                entity_type: None,
                category: None,
                package: None,
                tag: None,
            }))
            .await
            .expect_err("empty query is invalid");
        assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
    }

    #[tokio::test]
    async fn inspect_returns_structured_tree() {
        let result = server()
            .strudel_inspect(Parameters(ParseRequest {
                source: "s(\"bd sd\")".to_owned(),
                include_text: true,
                max_nodes: 1000,
            }))
            .await
            .expect("inspect succeeds");
        let value = result.structured_content.expect("structured content");
        assert_eq!(value["root"]["kind"], "source_file");
        assert!(!value["mini_notation"].as_array().expect("array").is_empty());
    }

    #[tokio::test]
    async fn missing_backends_are_tool_level_errors() {
        let request = AnalysisRequest {
            uri: "file:///test.strdl".to_owned(),
            source: "note(\"c3\")".to_owned(),
            version: 1,
            position: None,
        };
        let result = server()
            .strudel_validate(Parameters(request))
            .await
            .expect("tool-level error");
        assert_eq!(result.is_error, Some(true));
        assert_eq!(
            result.structured_content.expect("structured")["code"],
            "backend_unavailable"
        );
    }

    #[tokio::test]
    async fn parse_mini_and_pattern_structure_are_syntax_only() {
        let source = "bd sd [hh hh]";
        let request = MiniRequest {
            source: source.to_owned(),
            include_text: true,
            max_nodes: 1000,
            include_docs: false,
        };
        let parsed = server()
            .strudel_parse_mini(Parameters(request.clone()))
            .await
            .expect("parse mini succeeds");
        let value = parsed.structured_content.expect("structured content");
        assert_eq!(value["source"], source);
        assert_eq!(value["syntax_only"], true);
        assert_eq!(value["patterns"][0]["kind"], "mini_pattern");

        let structure = server()
            .strudel_pattern_structure(Parameters(request))
            .await
            .expect("structure succeeds");
        let value = structure.structured_content.expect("structured content");
        assert_eq!(value["syntax_only"], true);
        assert!(value["node_counts"]["mini_step"].as_u64().unwrap_or(0) >= 4);
        assert_eq!(value["diagnostics"].as_array().expect("array").len(), 0);
    }

    #[tokio::test]
    async fn pattern_structure_exposes_provenance_tagged_operator_docs() {
        let base = MiniRequest {
            source: "<bd hh>*2".to_owned(),
            include_text: true,
            max_nodes: 1000,
            include_docs: false,
        };
        let plain = server()
            .strudel_pattern_structure(Parameters(base.clone()))
            .await
            .expect("structure succeeds");
        let value = plain.structured_content.expect("structured");
        assert!(value.get("operator_docs").is_none());
        assert!(value["semantic_limits"].as_array().expect("limits").len() >= 4);

        let enriched = server()
            .strudel_pattern_structure(Parameters(MiniRequest {
                include_docs: true,
                ..base
            }))
            .await
            .expect("enriched structure succeeds");
        let value = enriched.structured_content.expect("structured");
        let docs = value["operator_docs"].as_array().expect("operator docs");
        let ids: Vec<&str> = docs
            .iter()
            .map(|item| item["doc_id"].as_str().expect("doc id"))
            .collect();
        assert!(ids.contains(&"operator.mini.alternate"), "{ids:?}");
        assert!(ids.contains(&"operator.mini.multiplication"), "{ids:?}");
        for doc in docs {
            assert_eq!(doc["verification"], "documentation_derived");
            assert!(!doc["sources"].as_array().expect("sources").is_empty());
            assert!(doc.get("semantics").is_some());
        }
    }

    #[tokio::test]
    async fn mini_tools_reject_empty_source() {
        let request = MiniRequest {
            source: "".to_owned(),
            include_text: true,
            max_nodes: 1000,
            include_docs: false,
        };
        let error = server()
            .strudel_parse_mini(Parameters(request))
            .await
            .expect_err("empty mini source is rejected");
        assert!(error.to_string().contains("source must not be empty"));
    }

    #[tokio::test]
    async fn find_examples_and_api_metadata_return_atlas_records() {
        let examples = server()
            .strudel_find_examples(Parameters(DocQuery {
                query: "polymeter".to_owned(),
                limit: 10,
                entity_type: None,
                category: None,
                package: None,
                tag: None,
            }))
            .await
            .expect("find examples succeeds");
        let value = examples.structured_content.expect("structured content");
        assert_eq!(value["dataset_version"], "0.2.1");
        assert!(!value["results"].as_array().expect("examples").is_empty());

        let metadata = server()
            .strudel_api_metadata(Parameters(MetadataRequest {
                id: "function.jux".to_owned(),
            }))
            .await
            .expect("metadata succeeds");
        let value = metadata.structured_content.expect("structured content");
        assert_eq!(value["entry"]["id"], "function.jux");
        assert!(value["entry"].get("details").is_some());
    }

    #[tokio::test]
    async fn api_metadata_rejects_unknown_and_empty_ids() {
        for id in ["", "not.a.real.entity"] {
            let error = server()
                .strudel_api_metadata(Parameters(MetadataRequest { id: id.to_owned() }))
                .await
                .expect_err("unknown id is a protocol error");
            assert!(!error.to_string().is_empty());
        }
    }

    #[tokio::test]
    async fn analysis_requests_with_bad_uri_or_version_are_rejected() {
        for (uri, version, expected) in [
            ("", 1, "uri must not be empty"),
            ("pattern.strdl", 1, "absolute URI"),
            ("file:///test.strdl", -1, "version must be non-negative"),
        ] {
            let result = server()
                .strudel_validate(Parameters(AnalysisRequest {
                    uri: uri.to_owned(),
                    source: "note(\"c3\")".to_owned(),
                    version,
                    position: None,
                }))
                .await
                .expect_err("invalid analysis request is a protocol error");
            let message = result.to_string();
            assert!(message.contains(expected), "{message}");
        }
    }

    #[tokio::test]
    async fn tier2_tools_report_unavailable_backend() {
        let request = AnalysisRequest {
            uri: "file:///tier2.strdl".to_owned(),
            source: "note(\"c3\")".to_owned(),
            version: 1,
            position: None,
        };
        let server = server();
        for (name, result) in [
            (
                "complete",
                server.strudel_complete(Parameters(request.clone())).await,
            ),
            (
                "symbols",
                server.strudel_symbols(Parameters(request.clone())).await,
            ),
            (
                "code_actions",
                server.strudel_code_actions(Parameters(request)).await,
            ),
        ] {
            let result = result.expect("tool-level error");
            assert_eq!(result.is_error, Some(true), "{name}");
            assert_eq!(
                result.structured_content.expect("structured")["code"],
                "backend_unavailable",
                "{name}"
            );
        }
    }

    #[tokio::test]
    async fn pattern_events_reports_unavailable_runtime_and_bad_bounds() {
        let valid = server()
            .strudel_pattern_events(Parameters(PatternRunRequest {
                source: "s(\"bd sd\")".to_owned(),
                max_events: 50,
                max_ms: 2000,
            }))
            .await
            .expect("tool-level error");
        assert_eq!(valid.is_error, Some(true));
        assert_eq!(
            valid.structured_content.expect("structured")["code"],
            "backend_unavailable"
        );

        for request in [
            PatternRunRequest {
                source: "".to_owned(),
                max_events: 50,
                max_ms: 2000,
            },
            PatternRunRequest {
                source: "s(\"bd\")".to_owned(),
                max_events: 999,
                max_ms: 2000,
            },
            PatternRunRequest {
                source: "s(\"bd\")".to_owned(),
                max_events: 50,
                max_ms: 99999,
            },
        ] {
            let error = server()
                .strudel_pattern_events(Parameters(request))
                .await
                .expect_err("invalid request is a protocol error");
            assert!(!error.to_string().is_empty());
        }
    }

    #[tokio::test]
    async fn format_rejects_invalid_utf16_range() {
        for range in [
            strudel_core::FormatRange {
                start_utf16: 5,
                end_utf16: 2,
            },
            strudel_core::FormatRange {
                start_utf16: 0,
                end_utf16: 100,
            },
        ] {
            let error = server()
                .strudel_format(Parameters(FormatRequest {
                    source: "note(\"c3\")".to_owned(),
                    options: json!({}),
                    range: Some(range),
                }))
                .await
                .expect_err("invalid range is rejected");
            assert!(!error.to_string().is_empty());
        }
    }

    #[tokio::test]
    async fn format_reports_missing_backend() {
        let result = server()
            .strudel_format(Parameters(FormatRequest {
                source: "note(\"c3\")".to_owned(),
                options: json!({}),
                range: None,
            }))
            .await
            .expect("tool-level error");
        assert_eq!(result.is_error, Some(true));
        assert_eq!(
            result.structured_content.expect("structured")["backend"],
            "formatter"
        );
    }
}
