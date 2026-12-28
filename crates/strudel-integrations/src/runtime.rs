//! Opt-in client for the dedicated muted runtime listener (ADR D-12).
//!
//! Reads a private `0600` grant file written by `strdl-nvim` and exchanges one
//! bounded NDJSON request over loopback TCP. The server never executes user
//! code in-process, never logs the grant token, and never falls back to an
//! empty success result on backend errors.

use std::{
    fs::{self, OpenOptions},
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};
use strudel_core::{BoxFuture, IntegrationError, PatternEvents, PatternRunRequest, PatternRuntime};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    time::timeout,
};

use crate::config::valid_loopback_endpoint;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_RESPONSE_BYTES: usize = 64 * 1024;
const MAX_GRANT_BYTES: u64 = 4096;

#[cfg(target_os = "linux")]
const NOFOLLOW_CLOEXEC: i32 = 0o400000 | 0o2000000;

#[cfg(target_os = "macos")]
const NOFOLLOW_CLOEXEC: i32 = 0o200000 | 0o1000000;

#[cfg(not(target_os = "linux"))]
unsafe extern "C" {
    fn geteuid() -> u32;
}

/// Reported when no muted runtime endpoint is configured.
pub struct UnavailablePatternRuntime {
    reason: String,
}

impl UnavailablePatternRuntime {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl PatternRuntime for UnavailablePatternRuntime {
    fn run<'a>(
        &'a self,
        _request: &'a PatternRunRequest,
    ) -> BoxFuture<'a, Result<PatternEvents, IntegrationError>> {
        let reason = self.reason.clone();
        Box::pin(async move { Err(IntegrationError::unavailable("runtime", reason)) })
    }
}

/// Client for the `strdl-nvim` dedicated muted runtime listener.
pub struct LoopbackPatternRuntime {
    endpoint: String,
    grant_file: PathBuf,
}

impl LoopbackPatternRuntime {
    /// Create a runtime client for a literal loopback endpoint and grant file.
    pub fn new(endpoint: String, grant_file: PathBuf) -> Result<Self, IntegrationError> {
        if !valid_loopback_endpoint(&endpoint) {
            return Err(IntegrationError::invalid_input(
                "runtime_endpoint must be literal 127.0.0.1:<port>",
            ));
        }
        Ok(Self {
            endpoint,
            grant_file,
        })
    }

    fn read_grant(&self) -> Result<(String, u64), IntegrationError> {
        let link = fs::symlink_metadata(&self.grant_file).map_err(|error| {
            IntegrationError::unavailable(
                "runtime",
                format!("cannot inspect runtime grant: {error}"),
            )
        })?;
        if link.file_type().is_symlink() {
            return Err(IntegrationError::BackendFailed {
                backend: "runtime".to_owned(),
                reason: "runtime grant symlink rejected".to_owned(),
            });
        }
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        options.custom_flags(NOFOLLOW_CLOEXEC);
        let mut file =
            options
                .open(&self.grant_file)
                .map_err(|error| IntegrationError::BackendFailed {
                    backend: "runtime".to_owned(),
                    reason: format!("cannot open runtime grant: {error}"),
                })?;
        let meta = file
            .metadata()
            .map_err(|error| IntegrationError::BackendFailed {
                backend: "runtime".to_owned(),
                reason: format!("cannot stat runtime grant: {error}"),
            })?;
        #[cfg(target_os = "linux")]
        let uid_matches = fs::metadata("/proc/self")
            .map(|process| process.uid() == meta.uid())
            .unwrap_or(false);
        #[cfg(not(target_os = "linux"))]
        let uid_matches = unsafe { geteuid() } == meta.uid();
        if !meta.is_file()
            || meta.mode() & 0o7777 != 0o600
            || meta.len() == 0
            || meta.len() > MAX_GRANT_BYTES
            || !uid_matches
        {
            return Err(IntegrationError::BackendFailed {
                backend: "runtime".to_owned(),
                reason: "runtime grant fd validation failed".to_owned(),
            });
        }
        let mut raw = String::new();
        file.read_to_string(&mut raw)
            .map_err(|error| IntegrationError::BackendFailed {
                backend: "runtime".to_owned(),
                reason: format!("cannot read runtime grant: {error}"),
            })?;
        let value: Value =
            serde_json::from_str(&raw).map_err(|error| IntegrationError::BackendFailed {
                backend: "runtime".to_owned(),
                reason: format!("invalid runtime grant JSON: {error}"),
            })?;
        let token = value["token"].as_str().ok_or_else(|| {
            IntegrationError::unavailable("runtime", "runtime grant missing token")
        })?;
        if token.len() < 32 || token.len() > 256 {
            return Err(IntegrationError::BackendFailed {
                backend: "runtime".to_owned(),
                reason: "runtime grant token length invalid".to_owned(),
            });
        }
        let generation = value["generation"].as_u64().ok_or_else(|| {
            IntegrationError::unavailable("runtime", "runtime grant missing generation")
        })?;
        let expires_at_ms = value["expires_at_ms"].as_u64().ok_or_else(|| {
            IntegrationError::unavailable("runtime", "runtime grant missing expiry")
        })?;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        if now_ms >= expires_at_ms {
            return Err(IntegrationError::unavailable(
                "runtime",
                "runtime grant expired; run :StrdlGrantMcpEval again",
            ));
        }
        Ok((token.to_owned(), generation))
    }
}

impl PatternRuntime for LoopbackPatternRuntime {
    fn run<'a>(
        &'a self,
        request: &'a PatternRunRequest,
    ) -> BoxFuture<'a, Result<PatternEvents, IntegrationError>> {
        Box::pin(async move {
            let (token, generation) = self.read_grant()?;
            let message = json!({
                "version": "strdl/1",
                "method": "evaluate_muted",
                "token": token,
                "generation": generation,
                "params": {
                    "source": request.source,
                    "max_events": request.max_events,
                    "max_ms": request.max_ms,
                },
            });
            let mut line = serde_json::to_string(&message)
                .map_err(|error| IntegrationError::Internal(format!("runtime request: {error}")))?;
            line.push('\n');
            let mut stream = timeout(REQUEST_TIMEOUT, TcpStream::connect(&self.endpoint))
                .await
                .map_err(|_| backend_failed("runtime connect timed out"))?
                .map_err(|error| {
                    IntegrationError::unavailable(
                        "runtime",
                        format!("cannot connect to muted runtime: {error}"),
                    )
                })?;
            let response = timeout(REQUEST_TIMEOUT, async {
                stream
                    .write_all(line.as_bytes())
                    .await
                    .map_err(|error| backend_failed(format!("runtime write: {error}")))?;
                stream
                    .flush()
                    .await
                    .map_err(|error| backend_failed(format!("runtime flush: {error}")))?;
                let mut reader = BufReader::new(stream).take((MAX_RESPONSE_BYTES + 1) as u64);
                let mut response = String::new();
                let read = reader
                    .read_line(&mut response)
                    .await
                    .map_err(|error| backend_failed(format!("runtime read: {error}")))?;
                if read == 0 {
                    return Err(backend_failed("runtime closed connection"));
                }
                if response.len() > MAX_RESPONSE_BYTES || !response.ends_with('\n') {
                    return Err(backend_failed("runtime response exceeds size limit"));
                }
                Ok(response)
            })
            .await
            .map_err(|_| backend_failed("runtime evaluation timed out"))??;

            let value: Value = serde_json::from_str(response.trim())
                .map_err(|error| backend_failed(format!("invalid runtime JSON: {error}")))?;
            if let Some(error) = value.get("error") {
                let code = error["code"].as_str().unwrap_or("runtime_error");
                let reason = error["message"]
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("runtime error: {code}"));
                if matches!(
                    code,
                    "consent_denied" | "token_expired" | "generation_stale"
                ) {
                    return Err(IntegrationError::unavailable("runtime", reason));
                }
                return Err(backend_failed(format!("{code}: {reason}")));
            }
            let result = value
                .get("result")
                .ok_or_else(|| backend_failed("runtime response missing 'result' or 'error'"))?;
            if result["evaluated"].as_bool() != Some(true)
                || result["audible"].as_bool() != Some(false)
            {
                return Err(backend_failed(
                    "runtime response did not assert evaluated=true and audible=false",
                ));
            }
            let truncated = result["truncated"]
                .as_bool()
                .ok_or_else(|| backend_failed("runtime response missing 'truncated' boolean"))?;
            let network_samples_blocked =
                result["network_samples_blocked"].as_bool().ok_or_else(|| {
                    backend_failed("runtime response missing 'network_samples_blocked' boolean")
                })?;
            let events = result["events"]
                .as_array()
                .ok_or_else(|| backend_failed("runtime response missing 'events' array"))?;
            if events.len() > request.max_events as usize {
                return Err(backend_failed(
                    "runtime returned more events than requested",
                ));
            }
            let mut parsed = Vec::with_capacity(events.len());
            for item in events {
                let onset = item["onset"]
                    .as_f64()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| backend_failed("runtime event missing finite 'onset'"))?;
                let duration = item["duration"]
                    .as_f64()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| backend_failed("runtime event missing finite 'duration'"))?;
                let value = item["value"]
                    .as_str()
                    .ok_or_else(|| backend_failed("runtime event missing 'value' string"))?;
                let kind = item["kind"]
                    .as_str()
                    .ok_or_else(|| backend_failed("runtime event missing 'kind' string"))?;
                if value.len() > 256 || kind.len() > 64 {
                    return Err(backend_failed("runtime event field exceeds bound"));
                }
                parsed.push(strudel_core::PatternEvent {
                    onset,
                    cycle: item["cycle"].as_u64().unwrap_or(0) as u32,
                    value: value.to_owned(),
                    kind: kind.to_owned(),
                    duration,
                });
            }
            let cycle_duration = match result.get("cycle_duration") {
                Some(Value::Null) | None => None,
                Some(value) => Some(
                    value
                        .as_f64()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| backend_failed("runtime cycle_duration is not finite"))?,
                ),
            };
            Ok(PatternEvents {
                evaluated: true,
                audible: false,
                runtime_version: result["runtime_version"]
                    .as_str()
                    .unwrap_or("unknown")
                    .to_owned(),
                events: parsed,
                cycle_duration,
                truncated,
                network_samples_blocked,
            })
        })
    }
}

fn backend_failed(reason: impl Into<String>) -> IntegrationError {
    IntegrationError::BackendFailed {
        backend: "runtime".to_owned(),
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        process::id,
        time::{SystemTime, UNIX_EPOCH},
    };

    use serde_json::json;
    use strudel_core::{PatternRunRequest, PatternRuntime};
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    use super::{LoopbackPatternRuntime, UnavailablePatternRuntime};

    fn request() -> PatternRunRequest {
        PatternRunRequest {
            source: "s(\"bd sd\")".to_owned(),
            max_events: 50,
            max_ms: 2000,
        }
    }

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_millis() as u64
    }

    #[tokio::test]
    async fn unavailable_runtime_reports_clear_reason() {
        let runtime = UnavailablePatternRuntime::new("no endpoint configured");
        let error = runtime.run(&request()).await.expect_err("unavailable");
        assert!(error.to_string().contains("no endpoint configured"));
    }

    #[tokio::test]
    async fn loopback_runtime_exchanges_muted_events() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let endpoint = format!("127.0.0.1:{}", listener.local_addr().expect("addr").port());
        let dir = std::env::temp_dir().join(format!("strudel-mcp-rt-{}-{}", id(), now_ms()));
        fs::create_dir_all(&dir).expect("dir");
        let grant = dir.join("grant.json");
        fs::write(
            &grant,
            json!({"token":"a".repeat(64),"generation":2,
            "expires_at_ms":now_ms()+60000})
            .to_string(),
        )
        .expect("write grant");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&grant, fs::Permissions::from_mode(0o600)).expect("chmod");
        }
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line).await.expect("read");
            let req: serde_json::Value = serde_json::from_str(&line).expect("json");
            assert_eq!(req["method"], "evaluate_muted");
            assert_eq!(req["generation"], 2);
            assert_eq!(req["token"], "a".repeat(64));
            let body = json!({"result":{"evaluated":true,"audible":false,
                "runtime_version":"test","events":[{"onset":0,"cycle":0,
                "value":"{\"s\":\"bd\"}","kind":"event","duration":0.5}],
                "cycle_duration":1,"truncated":false,"network_samples_blocked":false}});
            let mut writer = reader.into_inner();
            writer
                .write_all((body.to_string() + "\n").as_bytes())
                .await
                .expect("write");
        });
        let runtime = LoopbackPatternRuntime::new(endpoint, grant).expect("runtime");
        let outcome = runtime.run(&request()).await.expect("evaluation succeeds");
        assert!(outcome.evaluated);
        assert!(!outcome.audible);
        assert_eq!(outcome.events.len(), 1);
        assert_eq!(outcome.events[0].value, "{\"s\":\"bd\"}");
        server.await.expect("server task");
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[tokio::test]
    async fn runtime_error_codes_are_not_swallowed() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let endpoint = format!("127.0.0.1:{}", listener.local_addr().expect("addr").port());
        let dir = std::env::temp_dir().join(format!("strudel-mcp-rt-err-{}-{}", id(), now_ms()));
        fs::create_dir_all(&dir).expect("dir");
        let grant = dir.join("grant.json");
        fs::write(
            &grant,
            json!({"token":"a".repeat(64),"generation":1,
            "expires_at_ms":now_ms()+60000})
            .to_string(),
        )
        .expect("write grant");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&grant, fs::Permissions::from_mode(0o600)).expect("chmod");
        }
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line).await.expect("read");
            let body = json!({"error":{"code":"network_samples_blocked",
                "message":"offline muted evaluation"}});
            let mut writer = reader.into_inner();
            writer
                .write_all((body.to_string() + "\n").as_bytes())
                .await
                .expect("write");
        });
        let runtime = LoopbackPatternRuntime::new(endpoint, grant).expect("runtime");
        let error = runtime.run(&request()).await.expect_err("error reported");
        assert!(
            error.to_string().contains("network_samples_blocked"),
            "{error}"
        );
        server.await.expect("server task");
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn loopback_endpoint_grammar_is_strict() {
        for valid in ["127.0.0.1:1", "127.0.0.1:65535"] {
            assert!(crate::config::valid_loopback_endpoint(valid), "{valid}");
        }
        for invalid in [
            "127.0.0.1:0",
            "127.0.0.1:99999",
            "127.0.0.1:+80",
            "127.0.0.1:080",
            "localhost:8080",
            "http://127.0.0.1:8080",
        ] {
            assert!(
                !crate::config::valid_loopback_endpoint(invalid),
                "{invalid}"
            );
        }
    }

    #[tokio::test]
    async fn response_missing_completeness_flags_is_rejected() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let endpoint = format!("127.0.0.1:{}", listener.local_addr().expect("addr").port());
        let dir = std::env::temp_dir().join(format!("strudel-mcp-rt-flags-{}-{}", id(), now_ms()));
        fs::create_dir_all(&dir).expect("dir");
        let grant = dir.join("grant.json");
        fs::write(
            &grant,
            json!({"token":"a".repeat(64),"generation":1,
            "expires_at_ms":now_ms()+60000})
            .to_string(),
        )
        .expect("write grant");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&grant, fs::Permissions::from_mode(0o600)).expect("chmod");
        }
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line).await.expect("read");
            let body = json!({"result":{"evaluated":true,"audible":false,
                "runtime_version":"test","events":[],"cycle_duration":1}});
            let mut writer = reader.into_inner();
            writer
                .write_all((body.to_string() + "\n").as_bytes())
                .await
                .expect("write");
        });
        let runtime = LoopbackPatternRuntime::new(endpoint, grant).expect("runtime");
        let error = runtime
            .run(&request())
            .await
            .expect_err("missing flags rejected");
        assert!(error.to_string().contains("missing 'truncated'"), "{error}");
        server.await.expect("server task");
        fs::remove_dir_all(&dir).expect("cleanup");
    }
}
