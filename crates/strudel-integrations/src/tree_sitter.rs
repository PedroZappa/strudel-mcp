//! Structural parser backed by the published `tree-sitter-strudel` grammar.
//!
//! This adapter produces a backend-independent CST. It performs no Strudel
//! evaluation and reports grammar coverage explicitly.

use std::collections::BTreeMap;

use strudel_core::{
    BoxFuture, BytePoint, ByteSpan, CoverageInfo, Diagnostic, DiagnosticSource, IntegrationError,
    MiniOutcome, MiniRequest, ParseOutcome, ParseRequest, Severity, SourceRange, StructuredNode,
    SyntaxParser,
};
use tree_sitter::{Language, Node, Parser};

use crate::offsets::byte_to_location;

use crate::config::Limits;

const MAX_CONVERT_DEPTH: usize = 256;

const GRAMMAR_VERSION: &str = "3.0.2";
const PARSER_VERSION: &str = "0.25.10";

/// Structural parser for Strudel source text.
pub struct TreeSitterParser {
    language: Language,
    limits: Limits,
}

impl TreeSitterParser {
    /// Load the committed grammar.
    pub fn new(limits: Limits) -> Self {
        let language: Language = tree_sitter_strudel::LANGUAGE.into();
        Self { language, limits }
    }

    fn convert(
        &self,
        node: Node<'_>,
        source: &str,
        include_text: bool,
        budget: &mut usize,
        depth: usize,
    ) -> Result<(StructuredNode, bool), IntegrationError> {
        let span = ByteSpan {
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            start_point: point(node.start_position()),
            end_point: point(node.end_position()),
        };
        let mut fields: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut children = Vec::new();
        let mut truncated = false;

        if node.child_count() > 0 {
            let mut cursor = node.walk();
            cursor.goto_first_child();
            loop {
                if *budget == 0 || depth >= MAX_CONVERT_DEPTH {
                    truncated = true;
                    break;
                }
                *budget -= 1;
                let child = cursor.node();
                let field = cursor.field_name().map(str::to_owned);
                let (converted, child_truncated) =
                    self.convert(child, source, include_text, budget, depth + 1)?;
                truncated |= child_truncated;
                let index = children.len();
                if let Some(field) = field {
                    fields.entry(field).or_default().push(index);
                }
                children.push(converted);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
        }

        let text = if include_text {
            let value = node.utf8_text(source.as_bytes()).map_err(|error| {
                IntegrationError::Internal(format!(
                    "tree-sitter node {} has invalid UTF-8 bytes {}..{}: {error}",
                    node.kind(),
                    node.start_byte(),
                    node.end_byte()
                ))
            })?;
            Some(value.to_owned())
        } else {
            None
        };
        let result = StructuredNode {
            kind: node.kind().to_owned(),
            named: node.is_named(),
            span: Some(span),
            text,
            fields,
            children,
        };
        Ok((result, truncated))
    }

    fn mini_patterns(
        &self,
        root: Node<'_>,
        source: &str,
        budget: &mut usize,
    ) -> Result<Vec<StructuredNode>, IntegrationError> {
        let mut found = Vec::new();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if *budget == 0 {
                break;
            }
            if node.kind() == "mini_pattern" {
                *budget -= 1;
                let (converted, _) = self.convert(node, source, true, budget, 0)?;
                found.push(converted);
            }
            for index in (0..node.child_count()).rev() {
                if let Some(child) = node.child(index) {
                    stack.push(child);
                }
            }
        }
        Ok(found)
    }

    fn diagnostics(&self, root: Node<'_>, source: &str) -> Vec<Diagnostic> {
        let mut results = Vec::new();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if node.is_error() || node.is_missing() {
                let severity = if node.is_missing() {
                    Severity::Warning
                } else {
                    Severity::Error
                };
                let code = if node.is_missing() {
                    "missing-syntax"
                } else {
                    "syntax-error"
                };
                results.push(Diagnostic {
                    severity,
                    code: code.to_owned(),
                    message: if node.is_missing() {
                        "missing expected syntax".to_owned()
                    } else {
                        "unexpected syntax".to_owned()
                    },
                    source: DiagnosticSource::Syntax,
                    range: Some(SourceRange {
                        start: byte_to_location(source, node.start_byte()),
                        end: byte_to_location(source, node.end_byte()),
                    }),
                });
            }
            for index in (0..node.child_count()).rev() {
                if let Some(child) = node.child(index) {
                    stack.push(child);
                }
            }
        }
        results
    }
}

impl SyntaxParser for TreeSitterParser {
    fn parse<'a>(
        &'a self,
        request: &'a ParseRequest,
    ) -> BoxFuture<'a, Result<ParseOutcome, IntegrationError>> {
        Box::pin(async move {
            request.validate(self.limits.max_source_bytes, self.limits.max_nodes)?;

            let mut parser = Parser::new();
            parser
                .set_language(&self.language)
                .map_err(|error| IntegrationError::Internal(format!("set language: {error}")))?;
            let tree = parser
                .parse(request.source.as_bytes(), None)
                .ok_or_else(|| IntegrationError::Internal("parser returned no tree".to_owned()))?;
            let root = tree.root_node();
            let diagnostics = self.diagnostics(root, &request.source);
            let has_errors = root.has_error();

            // The request limit is authoritative; the config limit is a ceiling.
            let mut budget = request.max_nodes.min(self.limits.max_nodes) as usize;
            let (root_node, truncated_root) =
                self.convert(root, &request.source, request.include_text, &mut budget, 0)?;
            let mini_notation = self.mini_patterns(root, &request.source, &mut budget)?;

            Ok(ParseOutcome {
                root: root_node,
                diagnostics,
                mini_notation,
                coverage: CoverageInfo {
                    grammar: "strudel".to_owned(),
                    grammar_version: GRAMMAR_VERSION.to_owned(),
                    parser_version: PARSER_VERSION.to_owned(),
                    has_errors,
                    unsupported_constructs: Vec::new(),
                },
                truncated: truncated_root || budget == 0,
            })
        })
    }

    fn parse_mini<'a>(
        &'a self,
        request: &'a MiniRequest,
    ) -> BoxFuture<'a, Result<MiniOutcome, IntegrationError>> {
        Box::pin(async move {
            request.validate(self.limits.max_source_bytes, self.limits.max_nodes)?;
            let literal = serde_json::to_string(&request.source).map_err(|error| {
                IntegrationError::Internal(format!("mini-notation string literal: {error}"))
            })?;
            let wrapped = format!("s({literal})");
            let outcome = self
                .parse(&ParseRequest {
                    source: wrapped,
                    include_text: request.include_text,
                    max_nodes: request.max_nodes,
                })
                .await?;
            let mut outermost: Vec<StructuredNode> = Vec::new();
            for pattern in outcome.mini_notation {
                let is_nested = outermost.iter().any(|kept| {
                    matches!(
                        (kept.span.as_ref(), pattern.span.as_ref()),
                        (Some(outer), Some(inner))
                            if outer.start_byte <= inner.start_byte
                                && outer.end_byte >= inner.end_byte
                    )
                });
                if !is_nested {
                    outermost.push(pattern);
                }
            }
            let mut patterns = outermost;
            for pattern in &mut patterns {
                rebase_node(pattern, MINI_WRAPPER_PREFIX.len());
            }
            let mut diagnostics = outcome.diagnostics;
            for diagnostic in &mut diagnostics {
                if let Some(range) = &mut diagnostic.range {
                    if range.start.line == 0 {
                        range.start.utf16_column = range
                            .start
                            .utf16_column
                            .saturating_sub(MINI_WRAPPER_PREFIX.len() as u32);
                    }
                    if range.end.line == 0 {
                        range.end.utf16_column = range
                            .end
                            .utf16_column
                            .saturating_sub(MINI_WRAPPER_PREFIX.len() as u32);
                    }
                }
            }
            Ok(MiniOutcome {
                source: request.source.clone(),
                patterns,
                diagnostics,
                truncated: outcome.truncated,
                syntax_only: true,
                grammar_version: outcome.coverage.grammar_version,
            })
        })
    }
}

/// Prefix added to wrap mini-notation text in a JavaScript string literal.
const MINI_WRAPPER_PREFIX: &str = "s(\"";

fn rebase_node(node: &mut StructuredNode, prefix: usize) {
    if let Some(span) = &mut node.span {
        span.start_byte = span.start_byte.saturating_sub(prefix);
        span.end_byte = span.end_byte.saturating_sub(prefix);
        let prefix = prefix as u32;
        if span.start_point.row == 0 {
            span.start_point.byte_column = span.start_point.byte_column.saturating_sub(prefix);
        }
        if span.end_point.row == 0 {
            span.end_point.byte_column = span.end_point.byte_column.saturating_sub(prefix);
        }
    }
    for child in &mut node.children {
        rebase_node(child, prefix);
    }
}

fn point(value: tree_sitter::Point) -> BytePoint {
    BytePoint {
        row: value.row as u32,
        byte_column: value.column as u32,
    }
}

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };

    use strudel_core::{MiniRequest, ParseRequest, SyntaxParser};

    use super::TreeSitterParser;
    use crate::config::Limits;

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut context = Context::from_waker(Waker::noop());
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    fn request(source: &str) -> ParseRequest {
        ParseRequest {
            source: source.to_owned(),
            include_text: true,
            max_nodes: 1000,
        }
    }

    #[test]
    fn parses_method_chains() {
        let parser = TreeSitterParser::new(Limits::default());
        let outcome =
            block_on(parser.parse(&request("note(\"c3 e3\").gain(0.7)"))).expect("parse succeeds");
        assert_eq!(outcome.root.kind, "source_file");
        assert!(!outcome.coverage.has_errors);
        assert!(outcome.diagnostics.is_empty());
    }

    #[test]
    fn exposes_mini_notation_as_structured_cst() {
        let parser = TreeSitterParser::new(Limits::default());
        let outcome =
            block_on(parser.parse(&request("s(\"bd sd [hh hh]\")"))).expect("parse succeeds");
        assert!(!outcome.mini_notation.is_empty());
        assert!(
            outcome
                .mini_notation
                .iter()
                .all(|node| node.kind == "mini_pattern")
        );
    }

    #[test]
    fn parses_mini_notation_with_rebased_spans() {
        let parser = TreeSitterParser::new(Limits::default());
        let source = "bd sd [hh hh]";
        let outcome = block_on(parser.parse_mini(&MiniRequest {
            source: source.to_owned(),
            include_text: true,
            max_nodes: 1000,
            include_docs: false,
        }))
        .expect("mini parse succeeds");
        assert_eq!(outcome.source, source);
        assert!(outcome.syntax_only);
        assert_eq!(outcome.patterns.len(), 1);
        assert_eq!(outcome.patterns[0].kind, "mini_pattern");
        assert!(outcome.diagnostics.is_empty());
        let span = outcome.patterns[0].span.expect("span");
        assert_eq!(&source[span.start_byte..span.end_byte], source);
    }

    #[test]
    fn mini_notation_errors_are_reported_with_source_spans() {
        let parser = TreeSitterParser::new(Limits::default());
        let outcome = block_on(parser.parse_mini(&MiniRequest {
            source: "bd [hh".to_owned(),
            include_text: true,
            max_nodes: 1000,
            include_docs: false,
        }))
        .expect("mini parse succeeds");
        assert!(!outcome.diagnostics.is_empty());
        for diagnostic in &outcome.diagnostics {
            let range = diagnostic.range.expect("range");
            assert!(range.start.utf16_column <= 6);
            assert!(range.end.utf16_column <= 6);
        }
    }

    #[test]
    fn reports_syntax_errors_without_executing_source() {
        let parser = TreeSitterParser::new(Limits::default());
        let outcome = block_on(parser.parse(&request("s(\"bd sd"))).expect("parse succeeds");
        assert!(outcome.coverage.has_errors);
        assert!(!outcome.diagnostics.is_empty());
    }

    /// Regression: children must not be duplicated into `fields`, or a 20 KB
    /// source expands into a hundred-megabyte response.
    #[test]
    fn large_source_serializes_to_a_bounded_response() {
        let parser = TreeSitterParser::new(Limits::default());
        let source = "note(\"c3 e3 g3\").gain(0.7)\n".repeat(740);
        assert!(source.len() >= 19_000);
        let outcome = block_on(parser.parse(&request(&source))).expect("parse succeeds");
        let json = serde_json::to_string(&outcome).expect("serialize outcome");
        assert!(json.len() < 2_000_000, "response was {} bytes", json.len());
    }

    #[test]
    fn deeply_nested_source_is_truncated_without_stack_overflow() {
        let parser = TreeSitterParser::new(Limits::default());
        let mut source = String::from("let x = ");
        source.push_str(&"(".repeat(20_000));
        source.push('1');
        source.push_str(&")".repeat(20_000));
        assert!(source.len() <= 65_536);
        let outcome = block_on(parser.parse(&request(&source))).expect("parse succeeds");
        assert!(outcome.truncated, "deep nesting must set truncated");
    }
}
