use std::{future::Future, pin::Pin};

use crate::{
    error::IntegrationError,
    model::{
        AnalysisRequest, CodeActionOutcome, CompletionOutcome, DocEntry, DocHit, DocQuery,
        ExampleRef, Explanation, FormatCheck, FormatOutcome, FormatRequest, MiniAnalysis,
        MiniAnalysisRequest, MiniOutcome, MiniRequest, ParseOutcome, ParseRequest, PatternEvents,
        PatternRunRequest, ResourceBody, ResourceDescriptor, SessionContext, SymbolOutcome,
    },
};

/// A boxed future that is safe to send across a Tokio worker thread.
///
/// Trait methods use this alias instead of native `async fn` so the traits
/// remain object-safe and can be stored as `Arc<dyn Trait>` without pulling an
/// extra proc-macro dependency into the domain crate.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Ranked lookup over authoritative Strudel reference data.
pub trait DocumentationSource: Send + Sync {
    fn search<'a>(
        &'a self,
        query: &'a DocQuery,
    ) -> BoxFuture<'a, Result<Vec<DocHit>, IntegrationError>>;

    fn get<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<Option<DocEntry>, IntegrationError>>;

    fn find_examples<'a>(
        &'a self,
        query: &'a DocQuery,
    ) -> BoxFuture<'a, Result<Vec<ExampleRef>, IntegrationError>>;

    /// Version of the embedded documentation dataset, when the source tracks one.
    fn dataset_version(&self) -> Option<&str> {
        None
    }
}

/// Structural parsing of Strudel source into a backend-independent tree.
pub trait SyntaxParser: Send + Sync {
    fn parse<'a>(
        &'a self,
        request: &'a ParseRequest,
    ) -> BoxFuture<'a, Result<ParseOutcome, IntegrationError>>;

    /// Syntax-only mini-notation structure; no evaluation or timing semantics.
    fn parse_mini<'a>(
        &'a self,
        _request: &'a MiniRequest,
    ) -> BoxFuture<'a, Result<MiniOutcome, IntegrationError>> {
        Box::pin(async {
            Err(IntegrationError::unsupported(
                "mini_notation_structure",
                "parser does not expose mini-notation CST",
            ))
        })
    }
}

/// Semantic analysis exposed by the Strudel language server.
pub trait LanguageAnalyzer: Send + Sync {
    fn diagnostics<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<Vec<crate::model::Diagnostic>, IntegrationError>>;

    fn explain<'a>(
        &'a self,
        request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<Vec<Explanation>, IntegrationError>>;

    /// Bounded position-aware completions.
    fn complete<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<CompletionOutcome, IntegrationError>> {
        Box::pin(async {
            Err(IntegrationError::unsupported(
                "complete",
                "analyzer does not provide completion",
            ))
        })
    }

    /// Bounded document symbol outline.
    fn document_symbols<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<SymbolOutcome, IntegrationError>> {
        Box::pin(async {
            Err(IntegrationError::unsupported(
                "document_symbols",
                "analyzer does not provide document symbols",
            ))
        })
    }

    /// Bounded code action summaries; never applies edits.
    fn code_actions<'a>(
        &'a self,
        _request: &'a AnalysisRequest,
    ) -> BoxFuture<'a, Result<CodeActionOutcome, IntegrationError>> {
        Box::pin(async {
            Err(IntegrationError::unsupported(
                "code_actions",
                "analyzer does not provide code actions",
            ))
        })
    }
}

/// Source formatting delegated to strudel-formatter.
pub trait Formatter: Send + Sync {
    fn format<'a>(
        &'a self,
        request: &'a FormatRequest,
    ) -> BoxFuture<'a, Result<FormatOutcome, IntegrationError>>;

    fn check<'a>(
        &'a self,
        request: &'a FormatRequest,
    ) -> BoxFuture<'a, Result<FormatCheck, IntegrationError>>;
}

/// Reusable knowledge resources exposed over MCP.
pub trait ResourceProvider: Send + Sync {
    fn list(&self) -> BoxFuture<'_, Vec<ResourceDescriptor>>;

    fn read<'a>(
        &'a self,
        uri: &'a str,
    ) -> BoxFuture<'a, Result<Option<ResourceBody>, IntegrationError>>;
}

/// Opt-in, muted runtime evaluation of Strudel source (ADR D-12).
///
/// Implementations must never execute user code in-process and must keep
/// `audible: false` enforced by an isolated process.
pub trait PatternRuntime: Send + Sync {
    fn run<'a>(
        &'a self,
        _request: &'a PatternRunRequest,
    ) -> BoxFuture<'a, Result<PatternEvents, IntegrationError>> {
        Box::pin(async {
            Err(IntegrationError::unsupported(
                "pattern_events",
                "runtime evaluation is not configured",
            ))
        })
    }
}

/// Read-only provider for bounded live editor context snapshots.
pub trait SessionContextProvider: Send + Sync {
    fn read<'a>(&'a self) -> BoxFuture<'a, Result<SessionContext, IntegrationError>>;
}

/// Reserved for a future upstream headless mini-notation adapter.
///
/// No implementation is planned for milestone 1; a competing parser in this
/// repository is explicitly forbidden.
pub trait MiniNotationParser: Send + Sync {
    fn analyze<'a>(
        &'a self,
        request: &'a MiniAnalysisRequest,
    ) -> BoxFuture<'a, Result<MiniAnalysis, IntegrationError>>;
}

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        sync::Arc,
        task::{Context, Poll, Waker},
    };

    use super::*;
    use crate::error::IntegrationError;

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

    struct EmptyDocs;

    impl DocumentationSource for EmptyDocs {
        fn search<'a>(
            &'a self,
            _query: &'a DocQuery,
        ) -> BoxFuture<'a, Result<Vec<DocHit>, IntegrationError>> {
            Box::pin(async { Ok(Vec::new()) })
        }

        fn get<'a>(
            &'a self,
            _id: &'a str,
        ) -> BoxFuture<'a, Result<Option<DocEntry>, IntegrationError>> {
            Box::pin(async { Ok(None) })
        }

        fn find_examples<'a>(
            &'a self,
            _query: &'a DocQuery,
        ) -> BoxFuture<'a, Result<Vec<ExampleRef>, IntegrationError>> {
            Box::pin(async { Ok(Vec::new()) })
        }
    }

    #[test]
    fn documentation_source_is_object_safe() {
        let source: Arc<dyn DocumentationSource> = Arc::new(EmptyDocs);
        let query = DocQuery {
            query: "gain".to_owned(),
            limit: 10,
            entity_type: None,
            category: None,
            package: None,
            tag: None,
        };
        let hits = block_on(source.search(&query)).expect("search succeeds");
        assert!(hits.is_empty());
        assert!(
            block_on(source.get("method.gain"))
                .expect("get succeeds")
                .is_none()
        );
    }
}
