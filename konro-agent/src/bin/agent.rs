//! Standalone konro-agent binary for container execution.
//!
//! Reads configuration from environment variables and runs a single
//! agent task against a noren gateway, printing the result as JSON.
//!
//! # Environment variables
//!
//! | Variable | Required | Description |
//! |---|---|---|
//! | `NOREN_ENDPOINT` | yes | Gateway MCP URL (`NAVRA_ENDPOINT` accepted as the legacy alias — the navra→noren migration) |
//! | `NOREN_TOKEN` | no | Scoped capability token |
//! | `NOREN_MODEL_ENDPOINT` | yes | Model server URL (e.g. `http://model-server:8080/v1`) |
//! | `NOREN_MODEL_NAME` | no* | Model name (e.g. `nemotron-omni`) |
//! | `NOREN_PERSONA` | no | Persona name (loads from cognitive core) |
//! | `NOREN_TASK` | no* | Prompt/mandate to execute |
//! | `NOREN_MAX_ITERATIONS` | no | Iteration cap (default 30) |
//! | `NOREN_COGNITIVE_CORE` | no | Path to cognitive_core directory |
//! | `NOREN_OUTPUT_SCHEMA` | no | JSON schema to constrain model output format |
//!
//! *Poll mode: when `NOREN_TASK` is not set, the agent polls
//! `GET /api/agent/task` on the gateway (derived from
//! `NOREN_ENDPOINT`) with its token until a task is assigned, then
//! runs it and publishes the result to `POST /api/agent/result`.
//! This is how warm-pool Sandboxes receive per-spawn tasks without
//! per-spawn env, and how tasks are redelivered after a pod
//! restart. In poll mode the task, model name, persona, and
//! iteration cap come from the task spec; env values (if set) take
//! precedence. When `NOREN_SANDBOX_NAME` is set (downward API in
//! the warm-pool SandboxTemplate), it is sent as `X-Noren-Sandbox`
//! (plus the legacy `X-Navra-Sandbox` for pre-rename gateways) so
//! the gateway can route warm-pool adoption to the right teammate
//! and mint a fresh token.

use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use konro_agent::{Agent, Locality, ModelBackend, OpenAiBackend};

fn required_env(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} is required but not set"))
}

/// Task spec served by the gateway's `GET /api/agent/task`.
#[derive(Debug, Default)]
struct TaskSpec {
    task: Option<String>,
    model: Option<String>,
    persona: Option<String>,
    max_iterations: Option<usize>,
    temperature: Option<f32>,
    /// Fresh per-teammate capability token, present when the spec
    /// was served via warm-pool adoption (the caller presented only
    /// a pool bootstrap token). Replaces the bootstrap token for
    /// all subsequent calls.
    token: Option<String>,
}

impl TaskSpec {
    fn from_json(json: &serde_json::Value) -> Self {
        Self {
            task: json["task"].as_str().map(String::from),
            model: json["model"].as_str().map(String::from),
            persona: json["persona"].as_str().map(String::from),
            max_iterations: json["max_iterations"].as_u64().map(|v| v as usize),
            temperature: json["temperature"].as_f64().map(|v| v as f32),
            token: json["token"].as_str().map(String::from),
        }
    }
}

/// Derive a gateway API URL from the MCP endpoint URL
/// (`http://host:9315/mcp` → `http://host:9315{path}`).
fn api_url(endpoint: &str, path: &str) -> String {
    let base = endpoint.strip_suffix("/mcp").unwrap_or(endpoint);
    format!("{base}{path}")
}

/// Poll the gateway until a task is assigned. A 200 response with a
/// null task means the teammate exists but has not been messaged
/// yet — keep polling. 404 is also retried (the teammate may not be
/// registered at the gateway yet). Auth failures are fatal.
///
/// When `NOREN_SANDBOX_NAME` is set (downward API in the warm-pool
/// SandboxTemplate), it is sent as the `X-Noren-Sandbox` header
/// (plus the legacy `X-Navra-Sandbox` for pre-rename gateways) so
/// the gateway can map this pod to the teammate registered for the
/// adopted sandbox and mint a fresh token (warm-pool adoption).
async fn fetch_task_spec(endpoint: &str, token: Option<&str>) -> Result<TaskSpec, String> {
    let url = api_url(endpoint, "/api/agent/task");
    let client = konro_agent::http_client_with_timeout(Duration::from_secs(30));
    let deadline = Duration::from_secs(
        env::var("NOREN_TASK_POLL_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(600),
    );
    let started = std::time::Instant::now();
    let sandbox_name = env::var("NOREN_SANDBOX_NAME").ok();

    loop {
        let mut req = client.get(&url);
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        if let Some(ref s) = sandbox_name {
            // Canonical X-Noren-Sandbox + the legacy X-Navra-Sandbox
            // (navra→noren transition: pre-rename gateways read only
            // the legacy name; drop it when no pre-rename gateway
            // remains in any fleet).
            req = req.header("x-noren-sandbox", s);
            req = req.header("x-navra-sandbox", s);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("task fetch failed: {e}"))?;
        match resp.status() {
            reqwest::StatusCode::OK => {
                let json: serde_json::Value = resp
                    .json()
                    .await
                    .map_err(|e| format!("invalid task spec: {e}"))?;
                let spec = TaskSpec::from_json(&json);
                if spec.task.is_some() {
                    return Ok(spec);
                }
                // No task yet — keep polling below.
            }
            reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
                return Err("task fetch unauthorized: token rejected by gateway".to_string());
            }
            reqwest::StatusCode::NOT_FOUND => {
                // Teammate not registered yet — keep polling below.
            }
            status => {
                return Err(format!("task fetch failed with status {status}"));
            }
        }

        if started.elapsed() >= deadline {
            return Err(format!("no task assigned within {}s", deadline.as_secs()));
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

/// Publish the run result to the gateway. Failure is logged but not
/// fatal: stdout still carries the JSON result for log-based
/// collectors.
async fn publish_result(endpoint: &str, token: Option<&str>, result: &serde_json::Value) {
    let url = api_url(endpoint, "/api/agent/result");
    let client = konro_agent::http_client_with_timeout(Duration::from_secs(30));
    let mut req = client.post(&url).json(result);
    if let Some(t) = token {
        req = req.bearer_auth(t);
    }
    match req.send().await {
        Ok(resp) if resp.status().is_success() => {}
        Ok(resp) => eprintln!(
            "warning: result publish failed with status {}",
            resp.status()
        ),
        Err(e) => eprintln!("warning: result publish failed: {e}"),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_target(false)
        .init();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Where the gateway endpoint came from (konro #4 / S7 F8): the
/// legacy navra-era name still works (grandfathered standing pod
/// templates) but is warned about loudly at startup — a stale
/// template silently steering traffic is exactly the attack surface
/// the pentest flagged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EndpointSource {
    /// `NOREN_ENDPOINT` (canonical).
    Canonical,
    /// `NAVRA_ENDPOINT` (legacy, grandfathered — warn loudly).
    Legacy,
}

/// Resolve the gateway endpoint from the env contract (konro #4):
/// `NOREN_ENDPOINT` canonical, `NAVRA_ENDPOINT` grandfathered; empty
/// values count as unset (fail closed — an empty endpoint would send
/// the bearer token to a relative URL). The missing-endpoint error
/// names the canonical variable either way (the container smoke test
/// pins this output). Pure over the two env values so the precedence
/// is testable.
fn resolve_endpoint(
    noren_endpoint: Option<String>,
    navra_endpoint: Option<String>,
) -> Result<(String, EndpointSource), String> {
    let non_empty = |v: Option<String>| v.filter(|s| !s.trim().is_empty());
    match non_empty(noren_endpoint) {
        Some(v) => Ok((v, EndpointSource::Canonical)),
        None => match non_empty(navra_endpoint) {
            Some(v) => Ok((v, EndpointSource::Legacy)),
            None => Err(
                "NOREN_ENDPOINT is required but not set (the legacy NAVRA_ENDPOINT is also accepted)"
                    .to_string(),
            ),
        },
    }
}

/// Is this host private-class (plaintext http acceptable without an
/// explicit opt-in)? Loopback, RFC1918/link-local IPs, and
/// cluster-internal DNS names (`.svc`, `.local`, `.internal`,
/// `localhost`). Public hosts over plaintext http require
/// `NOREN_ENDPOINT_ALLOW_INSECURE_HTTP=1` — the token would cross
/// the internet in the clear.
fn host_is_private(host: Option<&str>) -> bool {
    let Some(host) = host else { return false };
    // The url crate renders IPv6 literals bracketed ("[::1]").
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
            std::net::IpAddr::V6(v6) => {
                v6.is_loopback() || v6.is_unicast_link_local() || v6.is_unique_local()
            }
        };
    }
    matches!(host, "localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".svc")
}

/// Validate an endpoint URL (konro #4): scheme must be https or
/// http; plaintext http to a NON-private host needs the explicit
/// `allow_insecure` opt-in (fail closed). Everything else — `file:`,
/// `unix:`, `ftp:`, garbage — is refused: the endpoint receives the
/// agent's bearer token, so a mis-pointed env value is a credential
/// exfil, not a connectivity hiccup.
fn validate_endpoint(url: &str, allow_insecure: bool) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("invalid endpoint {url:?}: {e}"))?;
    match parsed.scheme() {
        "https" => Ok(()),
        "http" => {
            if host_is_private(parsed.host_str()) || allow_insecure {
                Ok(())
            } else {
                Err(format!(
                    "refusing plaintext http endpoint {url:?} on a non-private host — the \
                     bearer token would cross the internet in the clear; set \
                     NOREN_ENDPOINT_ALLOW_INSECURE_HTTP=1 to opt in (konro #4)"
                ))
            }
        }
        other => Err(format!(
            "unsupported endpoint scheme {other:?} in {url:?} — https or http only (konro #4)"
        )),
    }
}

/// Do two endpoint URLs share an origin (scheme + host + port)?
/// Paths are ignored: the gateway endpoint (`…/mcp`) and its model
/// proxy (`…/v1`) are the same origin.
fn same_origin(a: &str, b: &str) -> Result<bool, String> {
    let ua = reqwest::Url::parse(a).map_err(|e| format!("invalid endpoint {a:?}: {e}"))?;
    let ub = reqwest::Url::parse(b).map_err(|e| format!("invalid endpoint {b:?}: {e}"))?;
    Ok(ua.scheme() == ub.scheme()
        && ua.host_str() == ub.host_str()
        && ua.port_or_known_default() == ub.port_or_known_default())
}

/// The model API key (konro #4 / S7 F8 — the token-exfil fix): the
/// gateway token is sent to the MODEL endpoint only when that
/// endpoint is the same origin as the gateway (the intended /v1
/// proxy pipeline flow, where the capability token authenticates
/// model traffic through the same safety/IFC/audit pipeline). A
/// different origin gets NO key — the gateway token never crosses
/// trust domains, and unauthenticated direct endpoints (llama.cpp,
/// Ollama) ignore the header anyway. `NOREN_MODEL_TOKEN` (the
/// explicit decoupling, empty default) always wins.
fn model_auth_key(
    model_endpoint: &str,
    gateway_endpoint: &str,
    model_token: Option<String>,
    gateway_token: Option<&str>,
) -> Option<String> {
    if model_token.is_some() {
        return model_token;
    }
    let same = same_origin(model_endpoint, gateway_endpoint).unwrap_or(false);
    if same {
        gateway_token.map(str::to_string)
    } else {
        tracing::warn!(
            "NOREN_MODEL_ENDPOINT {model_endpoint:?} is a different origin from the gateway \
             endpoint {gateway_endpoint:?} — sending no model auth key (the gateway token \
             never crosses trust domains); set NOREN_MODEL_TOKEN to authenticate explicitly \
             (konro #4)"
        );
        None
    }
}

async fn run() -> Result<(), String> {
    // navra→noren migration: NOREN_ENDPOINT canonical, the legacy
    // NAVRA_ENDPOINT still honored (standing pod templates set it).
    // The error names the canonical variable either way (the
    // container smoke test pins this output). The env contract is
    // TRUSTED INPUT (operator-owned) — validated, not blindly
    // honored: a mis-pointed endpoint receives the agent's bearer
    // token (konro #4 / S7 F8).
    let allow_insecure_http = env::var("NOREN_ENDPOINT_ALLOW_INSECURE_HTTP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let (endpoint, source) = resolve_endpoint(
        env::var("NOREN_ENDPOINT").ok(),
        env::var("NAVRA_ENDPOINT").ok(),
    )?;
    if source == EndpointSource::Legacy {
        tracing::warn!(
            "NAVRA_ENDPOINT (the legacy navra-era name) is the configured gateway endpoint \
             source — migrate the pod template to NOREN_ENDPOINT (grandfathered per the \
             rename; flagged per konro #4)"
        );
    }
    validate_endpoint(&endpoint, allow_insecure_http)?;
    let model_endpoint = required_env("NOREN_MODEL_ENDPOINT")?;
    validate_endpoint(&model_endpoint, allow_insecure_http)?;
    let token = env::var("NOREN_TOKEN").ok();

    // Poll mode when no task is baked into env: warm-pool adoption
    // or restart redelivery.
    let poll_spec = if env::var("NOREN_TASK").is_err() {
        Some(fetch_task_spec(&endpoint, token.as_deref()).await?)
    } else {
        None
    };

    // A fresh token from adoption replaces the (pool bootstrap)
    // env token for all subsequent calls — MCP auth, model calls,
    // and result publishing.
    let token = poll_spec.as_ref().and_then(|s| s.token.clone()).or(token);
    let token = token.filter(|t| !t.is_empty());

    let task = env::var("NOREN_TASK")
        .ok()
        .or_else(|| poll_spec.as_ref().and_then(|s| s.task.clone()))
        .ok_or("no task available (set NOREN_TASK or serve one via the gateway)")?;
    let model_name = env::var("NOREN_MODEL_NAME")
        .ok()
        .or_else(|| poll_spec.as_ref().and_then(|s| s.model.clone()))
        .ok_or("NOREN_MODEL_NAME is required but not set")?;
    let persona_name = env::var("NOREN_PERSONA")
        .ok()
        .or_else(|| poll_spec.as_ref().and_then(|s| s.persona.clone()));
    let cognitive_core_path = env::var("NOREN_COGNITIVE_CORE").ok();
    let output_schema: Option<serde_json::Value> = env::var("NOREN_OUTPUT_SCHEMA")
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let max_iterations: usize = env::var("NOREN_MAX_ITERATIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .or_else(|| poll_spec.as_ref().and_then(|s| s.max_iterations))
        .unwrap_or(30);
    let spec_temperature = poll_spec.as_ref().and_then(|s| s.temperature);
    let context_window: Option<u32> = env::var("NOREN_CONTEXT_WINDOW")
        .ok()
        .and_then(|v| v.parse().ok());

    // Build model backend (konro #4 / S7 F8): the gateway token
    // authenticates model calls ONLY when the model endpoint is the
    // gateway's own /v1 proxy (same origin) — so teammate model
    // traffic flows through the same safety/IFC/audit pipeline as
    // its tool calls. A different-origin model endpoint gets NO key
    // (the gateway token never crosses trust domains;
    // unauthenticated direct endpoints ignore the header) unless
    // NOREN_MODEL_TOKEN explicitly provides one.
    let model_token = env::var("NOREN_MODEL_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let model_api_key = model_auth_key(&model_endpoint, &endpoint, model_token, token.as_deref());
    let backend = OpenAiBackend::new(
        &model_endpoint,
        &model_name,
        model_api_key,
        Locality::Remote,
    );
    let backend_context_window = backend.context_window();

    // Start building the agent
    let mut builder = Agent::builder()
        .endpoint(&endpoint)
        .await
        .map_err(|e| format!("endpoint connection failed: {e}"))?;

    if let Some(ref t) = token {
        builder = builder.auth_token(t);
    }

    builder = builder
        .model(backend)
        .max_iterations(max_iterations)
        .temperature(spec_temperature.unwrap_or(0.3));

    if let Some(cw) = context_window.or(backend_context_window) {
        builder = builder.context_window_tokens(cw);
    }

    if let Some(schema) = output_schema {
        builder = builder.output_json_schema(schema);
    }

    // Load persona if both name and cognitive core path are provided
    if let (Some(name), Some(core_path)) = (&persona_name, &cognitive_core_path) {
        let forge = konro_cognitive::ForgeService::load(Path::new(core_path))
            .map_err(|e| format!("failed to load cognitive core from {core_path}: {e}"))?;
        builder = builder
            .persona(&forge, name)
            .map_err(|e| format!("failed to load persona '{name}': {e}"))?;
    }

    let mut agent = builder
        .build()
        .await
        .map_err(|e| format!("agent build failed: {e}"))?;

    // Run the task
    let result = agent
        .run(&task)
        .await
        .map_err(|e| format!("agent run failed: {e}"))?;

    // Print result as JSON
    let output = serde_json::json!({
        "output": result.response,
        "iterations": result.iterations,
        "tokens_in": result.input_tokens,
        "tokens_out": result.output_tokens,
        "compressed_chars_saved": result.compressed_chars_saved,
    });

    // In poll mode the gateway has no log collector pointed at this
    // pod — publish the result over HTTP. (Also prints to stdout for
    // log-based collectors and debugging.)
    if poll_spec.is_some() {
        publish_result(&endpoint, token.as_deref(), &output).await;
    }

    println!("{}", serde_json::to_string(&output).unwrap());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_url_strips_mcp_suffix() {
        assert_eq!(
            api_url("http://gw:9315/mcp", "/api/agent/task"),
            "http://gw:9315/api/agent/task"
        );
    }

    // --- konro #4 / S7 F8: the env-contract hardening ---

    #[test]
    fn endpoint_resolution_precedence_and_the_named_error() {
        // Canonical wins when both are set; the legacy name alone is
        // honored (grandfathered) but marked; neither is the named
        // error the container smoke greps for. Empty counts as unset
        // (fail closed).
        let (v, src) = resolve_endpoint(
            Some("http://noren:9315".into()),
            Some("http://legacy:9315".into()),
        )
        .unwrap();
        assert_eq!(v, "http://noren:9315");
        assert_eq!(src, EndpointSource::Canonical);

        let (v, src) = resolve_endpoint(None, Some("http://legacy:9315".into())).unwrap();
        assert_eq!(v, "http://legacy:9315");
        assert_eq!(src, EndpointSource::Legacy);

        let (v, src) =
            resolve_endpoint(Some("  ".into()), Some("http://legacy:9315".into())).unwrap();
        assert_eq!(src, EndpointSource::Legacy);
        assert_eq!(v, "http://legacy:9315");

        let err = resolve_endpoint(None, None).unwrap_err();
        assert!(
            err.contains("NOREN_ENDPOINT"),
            "the smoke test greps for the canonical name: {err}"
        );
        let err = resolve_endpoint(Some("".into()), None).unwrap_err();
        assert!(err.contains("NOREN_ENDPOINT"), "{err}");
    }

    #[test]
    fn endpoint_validation_rows() {
        // https is always fine; http is fine for private/loopback/
        // cluster hosts; http to a public host needs the explicit
        // opt-in; everything else is refused.
        validate_endpoint("https://gw.example.com:9315", false).unwrap();
        validate_endpoint("http://127.0.0.1:18999", false).unwrap();
        validate_endpoint("http://localhost:9315/mcp", false).unwrap();
        validate_endpoint("http://10.0.2.2:9315", false).unwrap();
        validate_endpoint("http://192.168.1.10:9315", false).unwrap();
        validate_endpoint("http://[::1]:9315", false).unwrap();
        validate_endpoint("http://noren.noren.svc:9315", false).unwrap();
        validate_endpoint("http://gw.home.local:9315", false).unwrap();
        validate_endpoint("http://fishtank.internal:9315", false).unwrap();
        // Public plaintext: refused without the opt-in, allowed with.
        assert!(validate_endpoint("http://gw.example.com:9315", false).is_err());
        validate_endpoint("http://gw.example.com:9315", true).unwrap();
        // Unsupported schemes and garbage: refused outright.
        assert!(validate_endpoint("ftp://gw:9315", true).is_err());
        assert!(validate_endpoint("file:///etc/passwd", true).is_err());
        assert!(validate_endpoint("unix:///run/gw.sock", true).is_err());
        assert!(validate_endpoint("not a url", true).is_err());
    }

    #[test]
    fn same_origin_rows() {
        // Paths are ignored (the gateway's /mcp and /v1 are one
        // origin); scheme/host/port decide.
        assert!(same_origin("http://gw:9315/mcp", "http://gw:9315/v1").unwrap());
        assert!(same_origin("http://gw:9315", "http://gw:9315").unwrap());
        assert!(!same_origin("http://gw:9315", "http://gw:9316").unwrap());
        assert!(!same_origin("http://gw:9315", "https://gw:9315").unwrap());
        assert!(!same_origin("http://gw:9315", "http://other:9315").unwrap());
        // Default ports normalize.
        assert!(same_origin("http://gw", "http://gw:80").unwrap());
        assert!(same_origin("https://gw", "https://gw:443").unwrap());
        assert!(!same_origin("http://gw", "https://gw").unwrap());
    }

    #[test]
    fn model_auth_key_rows() {
        // The S7 F8 fix: the gateway token reaches the model endpoint
        // only when it is the same origin (the /v1 proxy pipeline);
        // a different origin gets NOTHING; NOREN_MODEL_TOKEN always
        // wins.
        let gw = "http://gw:9315/mcp";
        let proxy = "http://gw:9315/v1";
        let foreign = "http://evil.example.com:18999/v1";

        // Same origin: the intended pipeline flow is preserved.
        assert_eq!(
            model_auth_key(proxy, gw, None, Some("cap-token")),
            Some("cap-token".to_string())
        );
        // Different origin: no key crosses the trust boundary.
        assert_eq!(model_auth_key(foreign, gw, None, Some("cap-token")), None);
        // The explicit decoupling wins everywhere.
        assert_eq!(
            model_auth_key(foreign, gw, Some("model-key".into()), Some("cap-token")),
            Some("model-key".to_string())
        );
        assert_eq!(
            model_auth_key(proxy, gw, Some("model-key".into()), Some("cap-token")),
            Some("model-key".to_string())
        );
        // No gateway token: nothing to leak.
        assert_eq!(model_auth_key(proxy, gw, None, None), None);
    }

    #[test]
    fn api_url_handles_endpoint_without_suffix() {
        assert_eq!(
            api_url("http://gw:9315", "/api/agent/result"),
            "http://gw:9315/api/agent/result"
        );
    }

    #[test]
    fn task_spec_parses_full_json() {
        let spec = TaskSpec::from_json(&serde_json::json!({
            "task": "analyze the dataset",
            "model": "granite3.3:8b",
            "persona": "analyst",
            "max_iterations": 12,
            "temperature": 0.1
        }));
        assert_eq!(spec.task.as_deref(), Some("analyze the dataset"));
        assert_eq!(spec.model.as_deref(), Some("granite3.3:8b"));
        assert_eq!(spec.persona.as_deref(), Some("analyst"));
        assert_eq!(spec.max_iterations, Some(12));
        assert_eq!(spec.temperature, Some(0.1));
    }

    #[test]
    fn task_spec_with_null_task_means_not_assigned() {
        let spec = TaskSpec::from_json(&serde_json::json!({
            "task": serde_json::Value::Null,
            "model": "granite3.3:8b"
        }));
        assert!(spec.task.is_none());
        assert!(spec.model.is_some());
    }

    #[test]
    fn task_spec_carries_adoption_token() {
        let spec = TaskSpec::from_json(&serde_json::json!({
            "task": "do the thing",
            "model": "granite3.3:8b",
            "token": "noren_cap_v1.abc.def"
        }));
        assert_eq!(spec.token.as_deref(), Some("noren_cap_v1.abc.def"));
    }
}
