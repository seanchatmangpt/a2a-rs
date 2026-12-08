# a2a-rs

`a2a-rs` is a Rust implementation of the Agent-to-Agent (A2A) Protocol. The repository is a Cargo workspace whose
core crate, `a2a-rs`, is described in its manifest as "Rust implementation of the Agent-to-Agent (A2A) Protocol"
(`a2a-rs/Cargo.toml`, `[package] description`). The crate doc in `a2a-rs/src/lib.rs` states that it provides a
type-safe, idiomatic A2A implementation with client and server roles, HTTP and WebSocket transports, streaming
updates, and feature flags for optional dependencies, laid out in a hexagonal (domain / port / adapter) architecture.
Around that core the workspace carries example agents, an MCP bridge, a web client library, and the OSIRIS and ggen
tooling crates (`Cargo.toml`, `[workspace] members`).

## Workspace layout

The root `Cargo.toml` declares ten members with `resolver = "2"`. Descriptions below are quoted from each crate's
`[package] description` where one is set.

| Member | What it is (source) |
| --- | --- |
| `a2a-rs` | Core A2A library, version 0.1.0, edition 2024, `rust-version = "1.85"`, MIT (`a2a-rs/Cargo.toml`) |
| `a2a-agents` | "Example agent implementations for the A2A Protocol"; ships the `reimbursement_demo` binary (`a2a-agents/Cargo.toml`, `a2a-agents/bin/reimbursement_demo.rs`) |
| `a2a-client` | "Generic web client library for building A2A agent frontends" (`a2a-client/Cargo.toml`) |
| `a2a-mcp` | "Integration between A2A Protocol and Rusty Model Context Protocol (RMCP)" (`a2a-mcp/Cargo.toml`) |
| `a2a-ap2` | No description set; a single `src/main.rs` plus `AP2_IMPLEMENTATION_PLAN.md` (`a2a-ap2/Cargo.toml`) |
| `ggen-optimizer` | "SPARQL CONSTRUCT query optimizer with static analysis and rewriting" (`ggen-optimizer/Cargo.toml`) |
| `osiris-compiler` | "Deterministic compiler for Osiris protocol operations" (`osiris-compiler/Cargo.toml`) |
| `osiris-macos` | "macOS Actuator Agent for the A2A Protocol - bounded real-world actuation" (`osiris-macos/Cargo.toml`) |
| `osiris-edge` | "Edge Gateway for OSIRIS CLM - single ingress point" (`osiris-edge/Cargo.toml`) |
| `osiris-marketplace` | No description set; library plus an `osiris-marketplace` binary gated on `pubsub` and `procurement-api` features (`osiris-marketplace/Cargo.toml`) |

Other directories at the root carry their own `Cargo.toml` but are not workspace members: `test-zai/`, `tests/`,
`ggen-differ/`, and `ggen-validator/` (compare `Cargo.toml` `[workspace] members` with
`git ls-tree -r --name-only HEAD`).
`spec/` holds the A2A protocol specification split into JSON schema files (`spec/README.md`). `terraform/` holds
Terraform for deployment (`terraform/README.md`, `terraform/main.tf`).

## Quick start: the reimbursement demo

The fastest way to see the protocol running is the reimbursement agent demo, which starts an agent backend and a
web frontend from one binary (`a2a-agents/README.md`, "Quick Start - Unified Demo"). It needs a Rust toolchain that
meets `rust-version = "1.85"` (`a2a-rs/Cargo.toml`).

Run the complete demo (agent backend plus web UI) from the `a2a-agents` crate, then open http://localhost:3000.
The second form below does the same from the workspace root.

```bash
$ git clone https://github.com/seanchatmangpt/a2a-rs.git
$ cd a2a-rs
$ cd a2a-agents
$ cargo run --bin reimbursement_demo

$ cargo run -p a2a-agents --bin reimbursement_demo
```

Per `a2a-agents/README.md`, the demo exposes the agent backend on `http://localhost:8080` (HTTP, JSON-RPC) and
`ws://localhost:8081` (WebSocket), and the web frontend on `http://localhost:3000`. Flags such as `--mode agent`,
`--mode frontend`, `--transport http`, and the port options are documented in the same file.

## Using the core library

The core crate is `a2a-rs` 0.1.0 (`a2a-rs/Cargo.toml`). Its default features are `server` and `tracing`; everything
else is opt-in through the `[features]` table:

- `client`, `http-client`, `ws-client` for client roles (`reqwest` or `tokio-tungstenite`).
- `server`, `http-server`, `ws-server` for server roles (`axum` / `tower` or `tokio-tungstenite`).
- `auth` for JWT, OAuth2, and OpenID Connect authenticators; `crypto` for Ed25519 receipts.
- `sqlx-storage` with `sqlite`, `postgres`, or `mysql`.
- `full` enables `http-client`, `ws-client`, `http-server`, `ws-server`, `tracing`, `auth`, `crypto`, `sqlite`,
  and `postgres` (note: `mysql` is not part of `full`).

```toml
[dependencies]
a2a-rs = { version = "0.1.0", features = ["http-client"] }
```

Whether 0.1.0 is available from crates.io was not verified from the tree; the manifest sets
`repository = "https://github.com/emillindfors/a2a-rs"` and the previous README pointed at crates.io and docs.rs,
while the origin remote for this checkout is `https://github.com/seanchatmangpt/a2a-rs`. A path dependency
(`a2a-rs = { path = "../a2a-rs", features = ["full"] }`, as `a2a-agents/Cargo.toml` line 11 uses) avoids the question.

### Client example (feature `http-client`)

Signatures below follow `a2a-rs/src/lib.rs` (crate doc) and `a2a-rs/src/services/client.rs` (`AsyncA2AClient`):
`Message::user_text` takes the text and a message id, and `send_task_message` takes the task id, the message, an
optional session id, and an optional history length. `AsyncA2AClient` is re-exported from `a2a_rs::services`
(`a2a-rs/src/lib.rs`, `pub use services::{... AsyncA2AClient ...}`), not from `a2a_rs::port`.

```rust
use a2a_rs::{HttpClient, Message};
use a2a_rs::services::AsyncA2AClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HttpClient::new("http://localhost:3030".to_string());

    let message = Message::user_text(
        "I need to submit a $50 lunch expense".to_string(),
        "msg-1".to_string(),
    );
    let task = client.send_task_message("task-123", &message, None, None).await?;

    println!("Response: {:?}", task);
    Ok(())
}
```

### Server example (feature `http-server`)

The shape follows the `rust,ignore` server doc in `a2a-rs/src/lib.rs`. `DefaultRequestProcessor::new` takes four
values (message handler, task manager, notification manager, agent info;
`a2a-rs/src/adapter/business/request_processor.rs`), and `SimpleAgentInfo::new` takes a name and a URL
(`a2a-rs/src/adapter/business/agent_info.rs`). The `My*` types are your own implementations of the port traits.

```rust
use a2a_rs::{DefaultRequestProcessor, HttpServer, SimpleAgentInfo};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent_info = SimpleAgentInfo::new("my-agent".to_string(), "https://api.example.com".to_string());
    let processor = DefaultRequestProcessor::new(
        MyMessageHandler::new(),
        MyTaskManager::new(),
        MyNotificationManager::new(),
        agent_info.clone(),
    );

    let server = HttpServer::new(processor, agent_info, "127.0.0.1:3030".to_string());
    server.start().await?;
    Ok(())
}
```

### Streaming example (feature `ws-client`)

`AsyncA2AClient` also declares `subscribe_to_task`, which takes a task id and an optional history length and
returns a stream of `StreamItem` (`a2a-rs/src/services/client.rs`, `pub trait AsyncA2AClient`); `WebSocketClient`
implements it in `a2a-rs/src/adapter/transport/websocket/client.rs`. `StreamItem` has the variants `Task`,
`StatusUpdate`, and `ArtifactUpdate` (`a2a-rs/src/services/client.rs`, `pub enum StreamItem`), and
`TaskStatusUpdateEvent` carries a `final_: bool` field (`a2a-rs/src/domain/events/task_events.rs`).

```rust
use a2a_rs::services::{AsyncA2AClient, StreamItem};
use a2a_rs::WebSocketClient;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WebSocketClient::new("ws://localhost:3030/ws".to_string());
    let mut stream = client.subscribe_to_task("task-456", None).await?;

    while let Some(result) = stream.next().await {
        match result? {
            StreamItem::Task(task) => println!("Initial task: {:?}", task),
            StreamItem::StatusUpdate(update) => {
                println!("Status: {:?}", update);
                if update.final_ { break; }
            }
            StreamItem::ArtifactUpdate(artifact) => println!("New artifact: {:?}", artifact),
        }
    }
    Ok(())
}
```

Runnable examples live in `a2a-rs/examples/` (for example `http_client_server.rs`, `websocket_client_server.rs`,
`sqlx_storage_demo.rs`, `auth_demo.rs`) with their required features declared in `a2a-rs/Cargo.toml` `[[example]]`
blocks, and in `examples/` at the workspace root (`examples/README.md`).

## Architecture

The core crate follows hexagonal architecture with three layers plus a services layer (`a2a-rs/src/lib.rs`,
`a2a-rs/src/adapter/`, `a2a-rs/src/application/`, `a2a-rs/src/domain/`, `a2a-rs/src/port/`, `a2a-rs/src/services/`):

```text
+-----------------------------------------------------------+
|                   Application Layer                        |
|  JSON-RPC handlers (application/handlers, json_rpc)        |
+---------------------------+-------------------------------+
                            |
+---------------------------+-------------------------------+
|                       Port Layer                          |
|  MessageHandler, TaskManager, StreamingHandler,           |
|  NotificationManager, Authenticator, AdmissionController  |
+---------------------------+-------------------------------+
                            |
+---------------------------+-------------------------------+
|                      Domain Layer                         |
|  Message, Part, Task, TaskState, AgentCard, Capabilities  |
+-----------------------------------------------------------+

Adapters (adapter/): transport (http, websocket), auth (jwt, oauth2), storage (sqlx, in-memory), business
```

Domain, port, and adapter rules are written up in `.claude/rules/architecture.md`, `domain-layer.md`,
`port-layer.md`, and `adapter-layer.md`, and enforced by `.claude/hooks/enforce-layers.sh`.

## Development

The `Justfile` at the root defines these recipes: `test`, `test-full`, `polish`, `build`, `clean`, `doc`, `publish`,
and `ci` (where `ci` runs `polish` then `test-full`). Prefix them with `just` from the workspace root, for example:

```bash
$ just build        # runs cargo build --workspace
$ just test         # runs cargo test --workspace
$ just polish       # runs cargo fmt --all, then clippy with -D warnings
$ just doc          # runs cargo doc --workspace --no-deps
```

GitHub Actions (`.github/workflows/rust.yml`, "Rust CI") runs on pushes and pull requests to `master` and performs
build, test, clippy with `-D warnings`, `rustfmt --check`, and `cargo doc --no-deps --all-features`. A second
workflow, `.github/workflows/r88-ggen-consumer.yml`, covers the ggen optimizer contract on its own branch and paths.

Two git submodules are declared in `.gitmodules`: `.ggen/runtime` (ggen) and `.ggen/marketplace` (ggen-marketplace),
both from the `seanchatmangpt` GitHub organisation. Clone with `--recurse-submodules` if you need them.

## Testing

Integration and unit tests for the core crate live in `a2a-rs/tests/` (spec compliance, property-based with proptest,
auth, crypto, SQLx storage, WebSocket, multi-transport, and payments vectors). The agent, MCP, and client crates carry
their own tests and examples; `a2a-mcp/tests/` holds the session manager and receipt initializer contract tests.

```bash
$ just test                                   # whole workspace
$ cd a2a-rs                                   # core crate only, next line
$ cargo test --all-features
```

## Documentation map

- `CLAUDE.md`: development guide (build and test commands, workspace members, CONSTRUCT workflow).
- `CONSTRUCT.md`: "A Hyperdimensional Information-Theoretic Calculus for Ontology-Driven Agent Protocol Synthesis".
- `docs/PARADIGM-SHIFT.md` and `docs/TPS-MAPPING.md`: the SCM-to-CCM transition and Toyota Production System mapping.
- `docs/HTTP_SERVER_FEATURES.md`, `docs/websocket-production-guide.md`,
  `docs/push_notification_delivery.md`: transport guides.
- `a2a-rs/docs/SQLx_Storage.md` and `a2a-rs/docs/POSTGRESQL_MYSQL_SUPPORT.md`: storage backends.
- `a2a-agents/README.md`, `a2a-mcp/README.md`, `a2a-client/README.md`, `osiris-macos/README.md`,
  `ggen-optimizer/README.md`: per-crate guides.
- `a2a-rs/README.md` and `a2a-rs/CHANGELOG.md`: crate-level README and changelog.
- `spec/README.md`: the A2A specification files used for compliance tests.
- `terraform/README.md`, `terraform/DEPLOYMENT_GUIDE.md`: infrastructure.

The root README at HEAD was last changed on 2026-02-09 (`git log -1 --format=%cI -- README.md`). Two links in the
previous root README do not resolve at HEAD: `CONTRIBUTING.md` and `LICENSE` are not in the tree
(`git ls-tree -r --name-only HEAD | rg -i '^(LICENSE|CONTRIBUTING)'` returns nothing). The core manifest declares
`license = "MIT"` (`a2a-rs/Cargo.toml`), as do `a2a-agents`, `a2a-client`, and the three `osiris-*` members that
set a license; `a2a-mcp` and `ggen-optimizer` declare `"MIT OR Apache-2.0"`, and `a2a-ap2` and
`osiris-marketplace` set none. No license file is tracked at the root.

## Constructive Code Manufacture

The repository documents a development method it calls Constructive Code Manufacture (CCM), replacing what it terms
Subjective Code Manufacture: protocol types are defined as RDF ontologies in `ggen/ontology/*.ttl`, rendered through
the Tera templates in `ggen/templates/`, with SPARQL CONSTRUCT as the generation query language (`CONSTRUCT.md`,
`docs/PARADIGM-SHIFT.md`, `docs/TPS-MAPPING.md`, `ggen/ggen.toml`). `ggen-optimizer` optimises those CONSTRUCT
queries (`ggen-optimizer/README.md`). Receipt generation and verification live in
`a2a-rs/src/services/receipt.rs` ("Cryptographic receipt validation system"). Admission control and refusal handling
live in `a2a-rs/src/adapter/business/firewall.rs` (the in-memory "Life Firewall admission controller") and
`a2a-rs/src/domain/core/firewall.rs`; `a2a-rs/src/services/firewall.rs` is only the async wrapper around that
controller, and `a2a-rs/src/services/coordinator.rs` is the TPS task coordinator, not a refusal handler.

## Repository status

| Field | Value (source) |
| --- | --- |
| As-of commit | `c5ab1430` (`git rev-parse HEAD`) |
| Branch | `master` (`git log -1 --format=%D`: `HEAD -> master, origin/master, origin/HEAD`) |
| Primary language | Rust: 118975 `.rs` lines in 386 files (`git ls-tree -r --name-only HEAD \| rg '\.rs$' \| wc -l`; per-file `git show HEAD:<path> \| wc -l` summed over those paths). Next by line count are `.md` at 36607 and `.json` at 6145; `.ttl` is 3470 (same per-extension sum) |
| Active source lines | 118975 (`.rs`, same command as above) |
| Last commit date | 2026-12-06T02:05:55-08:00 (`git log -1 --format=%cI`) |
| Status | active |
| Status evidence | HEAD landed 2 days before the 2026-12-08 as-of date, within the 30-day window; the newest (`c5ab1430`) and third-newest (`d9ff647`) commits are sweep preservation commits, separated by merge `ecb0865` (`git log -3 --format='%h %cI %s'`); the newest non-sweep change under `a2a-rs/src` or `a2a-mcp/src` is `5e0c0ed` on 2026-10-03 (`git log -3 --format='%h %cI %s' -- a2a-rs/src a2a-mcp/src`) |
