use thiserror::Error;

use crate::model::Diagnostic;

/// Failures that can occur inside a Strudel intelligence integration.
///
/// The MCP layer maps these to either tool-level errors the caller can see or
/// JSON-RPC protocol errors, according to `docs/architecture/shared-intelligence-api.md`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum IntegrationError {
    /// Malformed tool input, detected before any backend call.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// User-correctable Strudel syntax problem, with structured diagnostics.
    #[error("invalid Strudel syntax ({count} diagnostics)", count = .0.len())]
    InvalidSyntax(Vec<Diagnostic>),

    /// Capability not implemented by this build.
    #[error("unsupported capability {capability}: {reason}")]
    Unsupported { capability: String, reason: String },

    /// Required backend is missing or not configured.
    #[error("backend {backend} unavailable: {reason}")]
    BackendUnavailable { backend: String, reason: String },

    /// Backend started but failed or timed out.
    #[error("backend {backend} failed: {reason}")]
    BackendFailed { backend: String, reason: String },

    /// Internal defect; never used to conceal a known domain error.
    #[error("internal error: {0}")]
    Internal(String),
}

impl IntegrationError {
    /// Convenience constructor for invalid tool input.
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::InvalidInput(message.into())
    }

    /// Convenience constructor for an unimplemented capability.
    pub fn unsupported(capability: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::Unsupported {
            capability: capability.into(),
            reason: reason.into(),
        }
    }

    /// Convenience constructor for a missing backend.
    pub fn unavailable(backend: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::BackendUnavailable {
            backend: backend.into(),
            reason: reason.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IntegrationError;

    #[test]
    fn constructors_produce_expected_variants() {
        assert!(matches!(
            IntegrationError::invalid_input("bad query"),
            IntegrationError::InvalidInput(message) if message == "bad query"
        ));
        assert!(matches!(
            IntegrationError::unsupported("parse_mini", "no adapter"),
            IntegrationError::Unsupported { capability, reason }
                if capability == "parse_mini" && reason == "no adapter"
        ));
        assert!(matches!(
            IntegrationError::unavailable("node", "missing"),
            IntegrationError::BackendUnavailable { backend, reason }
                if backend == "node" && reason == "missing"
        ));
    }
}
