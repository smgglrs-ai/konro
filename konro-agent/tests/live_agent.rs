//! Live-path agent driver — `#[ignore]`-gated (the mint_live
//! precedent): run ONE konro-agent session against a real gateway
//! with a real model backend, the C2 dogfood wave's full-dogfood
//! vehicle (konro #1 / noren #3, the direction-B arc).
//!
//! The step-2 wave drove the gateway via scripted JSON-RPC (a
//! thin-client finding for the harness docs); this driver is the
//! next rung: the AGENT LAYER — a real model session (the provider
//! C1 verified: enmaas/glm-5.3 through the OpenAI-compat backend)
//! whose tool calls go through the gateway's MCP surface under a
//! persona token's grants, recording to the board itself.
//!
//! Environment:
//!
//! ```sh
//! KONRO_AGENT_ENDPOINT=http://127.0.0.1:9417/mcp \
//! KONRO_AGENT_TOKEN=$(cat auditor.token) \
//! KONRO_AGENT_MODEL_URL=https://api.enmaas.devshift.net/v1 \
//! KONRO_AGENT_MODEL=rits/zai-org/glm-5-3 \
//! KONRO_AGENT_API_KEY=... \
//! KONRO_AGENT_ALLOWED_TOOLS=gh_api_read,issue_comment \
//! KONRO_AGENT_PROMPT_FILE=/path/to/mandate.md \
//! KONRO_AGENT_MAX_ITERATIONS=6 \
//! cargo test -p konro-agent --test live_agent -- --ignored --nocapture
//! ```
//!
//! The prompt file carries the mandate (the persona law rides the
//! prompt — the driver does not synthesize identity). The run's
//! verdict prints under `KONRO_AGENT_RESULT=`: iterations, tokens,
//! and the final response (the board record the agent itself posted
//! is the durable one).

use konro_agent::{Agent, Locality, OpenAiBackend};

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

#[tokio::test]
#[ignore = "live agent: drives a real gateway + a real model provider; run manually with --ignored"]
async fn live_agent_run() {
    let endpoint = std::env::var("KONRO_AGENT_ENDPOINT").expect("KONRO_AGENT_ENDPOINT");
    let token = std::env::var("KONRO_AGENT_TOKEN").expect("KONRO_AGENT_TOKEN");
    let model_url = std::env::var("KONRO_AGENT_MODEL_URL").expect("KONRO_AGENT_MODEL_URL");
    let model = std::env::var("KONRO_AGENT_MODEL").expect("KONRO_AGENT_MODEL");
    let api_key = std::env::var("KONRO_AGENT_API_KEY").ok();
    let prompt_file = std::env::var("KONRO_AGENT_PROMPT_FILE").expect("KONRO_AGENT_PROMPT_FILE");
    let max_iterations: usize = env_or("KONRO_AGENT_MAX_ITERATIONS", "6")
        .parse()
        .expect("iterations parse");
    let max_tokens_per_run: u64 = env_or("KONRO_AGENT_MAX_TOKENS", "200_000")
        .parse()
        .expect("token cap parses");
    let allowed_tools: Vec<String> = env_or("KONRO_AGENT_ALLOWED_TOOLS", "")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();

    let prompt = std::fs::read_to_string(&prompt_file).expect("prompt file reads");

    // Remote provider → Locality::Remote (content crosses the trust
    // perimeter; the safety hooks' PII filter applies).
    let backend = OpenAiBackend::new(&model_url, &model, api_key, Locality::Remote);

    let mut builder = Agent::builder()
        .endpoint(&endpoint)
        .await
        .expect("MCP endpoint connects")
        .model(backend)
        .max_iterations(max_iterations)
        .max_tokens_per_run(max_tokens_per_run)
        .auth_token(&token);
    if !allowed_tools.is_empty() {
        builder = builder.allowed_tools(allowed_tools);
    }
    let mut agent = builder.build().await.expect("agent builds");

    let started = std::time::Instant::now();
    let result = agent.run(&prompt).await.expect("agent run completes");
    println!(
        "KONRO_AGENT_RESULT=iterations={} input_tokens={} output_tokens={} wall_secs={:.1}",
        result.iterations,
        result.input_tokens,
        result.output_tokens,
        started.elapsed().as_secs_f32()
    );
    println!("KONRO_AGENT_FINAL={}", result.response);
    assert!(
        result.iterations > 0 || !result.response.trim().is_empty(),
        "the agent must have done something (an empty run is a vacuous pass)"
    );
}
