# konro-agent

Client SDK for building AI agents that connect to MCP servers.

## Overview

Provides a high-level `Agent` with a builder pattern, an MCP client
with IFC taint tracking, a tool-use loop implementing the ReAct
pattern, and deterministic replay for repetitive tasks. Supports
cooperative signal delivery (interrupt/terminate/pause/resume) and
typed action classification with risk levels. External consumers
depend only on this crate and reach protocol/model/security types
through its re-exports.

## Standalone Binary

The crate includes a standalone `konro-agent` binary
(`src/bin/agent.rs`) for containerized execution. It reads
configuration from environment variables and runs a single agent
task, printing the result as JSON.

### Environment Variables

> **The env contract is TRUSTED INPUT (operator-owned)** — konro #4 /
> the S7 pentest's F8 finding: the agent sends its capability token
> as the gateway bearer credential, so the endpoints are validated at
> startup, not blindly honored. Scheme must be `https` or `http`;
> plaintext `http` to a non-private host (public DNS or IP) requires
> the explicit `NOREN_ENDPOINT_ALLOW_INSECURE_HTTP=1` opt-in.
> Cluster-internal and RFC1918/loopback hosts are private-class.

| Variable | Required | Description |
|---|---|---|
| `NOREN_ENDPOINT` | yes | Gateway MCP URL (canonical; the legacy `NAVRA_ENDPOINT` is grandfathered and warned loudly at startup) |
| `NOREN_TOKEN` | no | Scoped capability token (gateway bearer credential) |
| `NOREN_MODEL_ENDPOINT` | yes | Model server OpenAI-compat URL (validated like the gateway endpoint) |
| `NOREN_MODEL_TOKEN` | no | Explicit model API key. Empty default. When unset, the gateway token authenticates model calls ONLY against a same-origin model endpoint (the gateway's `/v1` proxy pipeline); a different-origin model endpoint gets NO key — the gateway token never crosses trust domains |
| `NOREN_MODEL_NAME` | yes | Model name (e.g. `granite3.3:8b`) |
| `NOREN_PERSONA` | no | Persona name (loads from cognitive core) |
| `NOREN_TASK` | yes | Prompt/mandate to execute |
| `NOREN_MAX_ITERATIONS` | no | Iteration cap (default 30) |
| `NOREN_COGNITIVE_CORE` | no | Path to cognitive_core directory |
| `NOREN_ENDPOINT_ALLOW_INSECURE_HTTP` | no | Opt-in for plaintext `http` to non-private hosts (default: refuse) |

### Container Usage

Build the container image using `Dockerfile.agent` at the workspace
root:

```bash
podman build -f Dockerfile.agent -t konro-agent:latest .
```

Run an agent in a container:

```bash
podman run --rm \
  --network=slirp4netns:allow_host_loopback=true \
  -e NOREN_ENDPOINT=http://10.0.2.2:9400/mcp \
  -e NOREN_MODEL_ENDPOINT=http://10.0.2.2:8091/v1 \
  -e NOREN_MODEL_NAME=granite3.3:8b \
  -e NOREN_TASK="Summarize the project status" \
  konro-agent:latest
```

The container uses `slirp4netns:allow_host_loopback=true` to reach
the host-bound model server and gateway via `10.0.2.2`.

### Architecture

In containerized mode, the noren-server orchestrates:

- **Model server** (1 container): `llama-server` with GPU
  passthrough. Shared by all agents.
- **Agent sandboxes** (N containers): `konro-agent` binary,
  no GPU access. Connect to the model server for inference and
  to the gateway for MCP tools.

The `[budget]` config in `config.toml` controls this:

```toml
[budget]
containerized = true
max_parallel = 2
model_server_image = "docker.io/vllm/vllm-openai:latest"
agent_image = "konro-agent:latest"
```

When Podman is unavailable or `containerized` is not set, agents
run in-process within the noren-server.

## Key types

- `Agent` / `AgentBuilder` -- configure and run an agent
- `McpClient` -- MCP client with IFC taint tracking
- `run_tool_loop` / `ToolLoopConfig` / `ToolLoopResult` -- ReAct
  tool-use loop
- Re-exports from `noren-protocol`, `noren-model`, and
  `noren-security` for SDK ergonomics

## Library Usage

```rust
use konro_agent::{Agent, OpenAiBackend, Locality};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let model = OpenAiBackend::new(
        "http://localhost:11434/v1", "granite3.3:8b", None, Locality::Local,
    );
    let mut agent = Agent::builder()
        .endpoint("http://localhost:3000/mcp").await?
        .model(model)
        .system_prompt("You are a helpful assistant.")
        .build()?;
    let result = agent.run("List the git status").await?;
    println!("{}", result.response);
    Ok(())
}
```

## Dependency layer

```
noren-protocol + noren-model + noren-security + konro-cognitive
    |
konro-agent
```

## Reference

See [DESIGN.md](../DESIGN.md) for the agent SDK architecture,
tool-use loop design, and containerized agent execution.
