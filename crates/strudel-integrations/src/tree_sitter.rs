//! Structural parser backed by the published `tree-sitter-strudel` grammar.
//!
//! This adapter produces a backend-independent CST. It performs no Strudel
//! evaluation and reports grammar coverage explicitly.

use std::collections::BTreeMap;

use strudel_core::{
    BoxFuture, BytePoint, ByteSpan, CoverageInfo, Diagnostic, DiagnosticSource, IntegrationError,
    ParseOutcome, ParseRequest, Severity, SourceRange, StructuredNode, SyntaxParser,
};
use tree_sitter::{Language, Node, Parser};

use crate::offsets::byte_to_location;

use crate::config::Limits;

const GRAMMAR_VERSION: &str = "2.2.1";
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
                if *budget == 0 {
                    truncated = true;
                    break;
                }
                *budget -= 1;
                let child = cursor.node();
                let field = cursor.field_name().map(str::to_owned);
                let (converted, child_truncated) =
                    self.convert(child, source, include_text, budget)?;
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
                let (converted, _) = self.convert(node, source, true, budget)?;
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
                self.convert(root, &request.source, request.include_text, &mut budget)?;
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

    use strudel_core::{ParseRequest, SyntaxParser};

    use super::TreeSitterParser;
    use crate::config::Limits;

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut context = Context::from_waker(Waker::noop());
        let mut future = Box::pin(future);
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
}
