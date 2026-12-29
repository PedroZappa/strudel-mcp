//! Bounded, opt-in live editor context from an allow-listed snapshot file.
//!
//! The server reads only the single path configured through
//! `STRUDEL_MCP_CONTEXT_FILE`; it never scans directories, reads other files,
//! evaluates code, or opens network connections.

use std::{
    fs::{self, OpenOptions},
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use strudel_core::{BoxFuture, IntegrationError, SessionContext, SessionContextProvider};

#[cfg(target_os = "linux")]
const NOFOLLOW_CLOEXEC: i32 = 0o400000 | 0o2000000;
#[cfg(target_os = "macos")]
const NOFOLLOW_CLOEXEC: i32 = 0o200000 | 0o1000000;

#[cfg(not(target_os = "linux"))]
unsafe extern "C" {
    fn geteuid() -> u32;
}

const MAX_SNAPSHOT_BYTES: u64 = 64 * 1024;
const MAX_EXCERPT_BYTES: usize = 16 * 1024;
const MAX_DIAGNOSTICS: usize = 50;
const MAX_AGE: Duration = Duration::from_secs(30);

/// Reads an editor-written JSON snapshot from one configured path.
pub struct FileContextProvider {
    path: PathBuf,
    now: fn() -> u64,
}

impl FileContextProvider {
    /// Create a provider rooted at the explicitly configured context file.
    pub fn new(path: PathBuf) -> Self {
        Self { path, now: now_ms }
    }

    fn read_snapshot(&self) -> Result<SessionContext, IntegrationError> {
        // Match the ADR-0083 grant reader: reject symlinks, open the fd with
        // O_NOFOLLOW|O_CLOEXEC and fstat uid/mode/size before reading from the
        // fd itself. Never expose the local path in client-facing errors.
        let link = fs::symlink_metadata(&self.path).map_err(|_| {
            IntegrationError::unavailable(
                "context",
                "cannot read context snapshot; enable editor.mcp.context in strdl-nvim",
            )
        })?;
        if link.file_type().is_symlink() {
            return Err(IntegrationError::BackendFailed {
                backend: "context".to_owned(),
                reason: "context snapshot symlink rejected".to_owned(),
            });
        }
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        options.custom_flags(NOFOLLOW_CLOEXEC);
        let mut file = options.open(&self.path).map_err(|_| {
            IntegrationError::unavailable(
                "context",
                "cannot open context snapshot; enable editor.mcp.context in strdl-nvim",
            )
        })?;
        let metadata = file
            .metadata()
            .map_err(|_| IntegrationError::BackendFailed {
                backend: "context".to_owned(),
                reason: "context snapshot fd validation failed".to_owned(),
            })?;
        #[cfg(target_os = "linux")]
        let uid_matches = fs::metadata("/proc/self")
            .map(|process| process.uid() == metadata.uid())
            .unwrap_or(false);
        #[cfg(not(target_os = "linux"))]
        let uid_matches = unsafe { geteuid() } == metadata.uid();
        if !metadata.is_file()
            || metadata.mode() & 0o7777 != 0o600
            || !uid_matches
            || metadata.len() == 0
            || metadata.len() > MAX_SNAPSHOT_BYTES
        {
            return Err(IntegrationError::BackendFailed {
                backend: "context".to_owned(),
                reason: "context snapshot fd validation failed".to_owned(),
            });
        }
        let mut raw = String::new();
        file.read_to_string(&mut raw)
            .map_err(|_| IntegrationError::BackendFailed {
                backend: "context".to_owned(),
                reason: "context snapshot read failed".to_owned(),
            })?;
        let context: SessionContext =
            serde_json::from_str(&raw).map_err(|error| IntegrationError::BackendFailed {
                backend: "context".to_owned(),
                reason: format!("invalid context snapshot: {error}"),
            })?;
        context.validate(MAX_EXCERPT_BYTES, MAX_DIAGNOSTICS)?;

        let now = (self.now)();
        if context.captured_at_ms > now.saturating_add(5_000) {
            return Err(IntegrationError::BackendFailed {
                backend: "context".to_owned(),
                reason: "context snapshot timestamp is in the future".to_owned(),
            });
        }
        let age_ms = now.saturating_sub(context.captured_at_ms);
        if age_ms > MAX_AGE.as_millis() as u64 {
            return Err(IntegrationError::unavailable(
                "context",
                format!(
                    "context snapshot is stale ({}s old, limit {}s); check the editor heartbeat",
                    age_ms / 1000,
                    MAX_AGE.as_secs()
                ),
            ));
        }
        Ok(context)
    }
}

impl SessionContextProvider for FileContextProvider {
    fn read<'a>(&'a self) -> BoxFuture<'a, Result<SessionContext, IntegrationError>> {
        Box::pin(async move { self.read_snapshot() })
    }
}

/// Reported when no context file is configured.
pub struct UnavailableSessionContext {
    reason: String,
}

impl UnavailableSessionContext {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl SessionContextProvider for UnavailableSessionContext {
    fn read<'a>(&'a self) -> BoxFuture<'a, Result<SessionContext, IntegrationError>> {
        let reason = self.reason.clone();
        Box::pin(async move { Err(IntegrationError::unavailable("context", reason)) })
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        process::id,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };

    use strudel_core::{
        ContextDiagnostic, ContextLocation, IntegrationError, SessionContext,
        SessionContextProvider,
    };

    use super::{FileContextProvider, UnavailableSessionContext};

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_millis() as u64
    }

    fn fixture_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("strudel-mcp-ctx-{name}-{}-{}", id(), now_ms()))
    }

    fn write_snapshot(path: &std::path::Path, context: &SessionContext) {
        use std::os::unix::fs::PermissionsExt;
        fs::write(path, serde_json::to_string(context).expect("serialize")).expect("write");
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).expect("chmod");
    }

    fn valid_context() -> SessionContext {
        SessionContext {
            uri: "file:///live.strdl".to_owned(),
            version: 1,
            language_id: "strudel".to_owned(),
            cursor: ContextLocation {
                line: 0,
                utf16_column: 12,
            },
            selection: None,
            pattern_excerpt: "s(\"bd sd\")".to_owned(),
            diagnostics: vec![ContextDiagnostic {
                severity: "information".to_owned(),
                code: "unknown-global".to_owned(),
                message: "Unknown Strudel function".to_owned(),
            }],
            captured_at_ms: now_ms(),
        }
    }

    #[tokio::test]
    async fn reads_a_valid_context_snapshot() {
        let path = fixture_path("valid.json");
        write_snapshot(&path, &valid_context());
        let provider = FileContextProvider::new(path);
        let context = provider.read().await.expect("read succeeds");
        assert_eq!(context.uri, "file:///live.strdl");
        assert_eq!(context.pattern_excerpt, "s(\"bd sd\")");
    }

    #[tokio::test]
    async fn missing_file_is_a_clear_unavailable_error() {
        let provider = FileContextProvider::new(fixture_path("missing.json"));
        let error = provider.read().await.expect_err("missing snapshot fails");
        assert!(matches!(error, IntegrationError::BackendUnavailable { .. }));
        assert!(error.to_string().contains("editor.mcp.context"), "{error}");
    }

    #[tokio::test]
    async fn stale_snapshot_is_rejected() {
        let path = fixture_path("stale.json");
        let mut context = valid_context();
        context.captured_at_ms = now_ms() - Duration::from_secs(60).as_millis() as u64;
        write_snapshot(&path, &context);
        let error = FileContextProvider::new(path)
            .read()
            .await
            .expect_err("stale snapshot fails");
        assert!(error.to_string().contains("stale"), "{error}");
    }

    #[tokio::test]
    async fn unknown_fields_and_oversized_excerpts_are_rejected() {
        let path = fixture_path("unknown.json");
        fs::write(&path, r#"{"uri":"file:///a.strdl","version":1,"language_id":"strudel","cursor":{"line":0,"utf16_column":0},"pattern_excerpt":"","captured_at_ms":0,"secret":"token"}"#)
            .expect("write");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod");
        let error = FileContextProvider::new(path.clone())
            .read()
            .await
            .expect_err("unknown field fails");
        assert!(
            error.to_string().contains("invalid context snapshot"),
            "{error}"
        );

        let mut context = valid_context();
        context.pattern_excerpt = "a".repeat(17 * 1024);
        write_snapshot(&path, &context);
        let error = FileContextProvider::new(path)
            .read()
            .await
            .expect_err("oversized excerpt fails");
        assert!(error.to_string().contains("exceeds"), "{error}");
    }

    #[tokio::test]
    async fn symlinked_or_world_readable_context_snapshots_are_rejected() {
        let target = fixture_path("target.json");
        write_snapshot(&target, &valid_context());
        let link = fixture_path("link.json");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        let error = FileContextProvider::new(link)
            .read()
            .await
            .expect_err("symlink fails");
        assert!(error.to_string().contains("symlink"), "{error}");
        assert!(
            !error.to_string().contains("target.json"),
            "path must not leak"
        );

        let insecure = fixture_path("insecure.json");
        write_snapshot(&insecure, &valid_context());
        fs::set_permissions(&insecure, fs::Permissions::from_mode(0o644)).expect("chmod");
        let error = FileContextProvider::new(insecure)
            .read()
            .await
            .expect_err("mode fails");
        assert!(error.to_string().contains("fd validation"), "{error}");
    }

    #[tokio::test]
    async fn disabled_default_provider_reports_explicit_unavailable_error() {
        let provider = UnavailableSessionContext::new("context disabled");
        let error = provider.read().await.expect_err("disabled context fails");
        assert!(matches!(error, IntegrationError::BackendUnavailable { .. }));
        assert!(error.to_string().contains("context disabled"), "{error}");
    }
}
