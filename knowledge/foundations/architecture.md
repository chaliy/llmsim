---
type: Specification
title: "LLMSim Architecture"
description: "Crate layout, module organization, request flow, and model profiles."
tags:
  - llmsim
  - foundations
---
# LLMSim Architecture

## Project Structure

LLMSim's core is a Rust crate with both library and binary targets. The repo is a
Cargo workspace: the Python and Node packages live in `crates/` (see
[Python and Node Bindings](language-bindings.md)).

```
llmsim/
├── Cargo.toml          # Single package with [lib] and [[bin]] sections
├── src/
│   ├── lib.rs          # Library entry point (public API)
│   ├── main.rs         # Binary entry point (CLI)
│   ├── cli/            # CLI-specific modules
│   │   ├── mod.rs      # Server runner
│   │   ├── server.rs   # Embeddable start_server / ServerHandle
│   │   ├── config.rs   # Configuration loading
│   │   ├── handlers.rs # HTTP request handlers (OpenAI + OpenResponses)
│   │   ├── anthropic_handlers.rs # Anthropic Messages + Models handlers
│   │   ├── typesafe_handlers.rs # TypeSafe System One + Models handlers
│   │   ├── ws_handler.rs # WebSocket request handler
│   │   └── state.rs    # Application state (config + stats)
│   ├── tui/            # Terminal UI dashboard
│   │   ├── mod.rs      # TUI module entry point
│   │   ├── app.rs      # Application state and tuika host loop
│   │   └── ui.rs       # tuika view tree (ratatui widgets via RatatuiView)
│   ├── openai/         # OpenAI API types
│   │   ├── mod.rs
│   │   ├── types.rs
│   │   ├── models.rs   # Model profiles from models.dev
│   │   ├── responses.rs # Responses API types
│   │   ├── images.rs   # Image generation (gpt-image) types + streaming events
│   │   └── websocket.rs # WebSocket (Realtime) types
│   ├── openresponses/  # OpenResponses API types (https://www.openresponses.org)
│   │   ├── mod.rs
│   │   ├── types.rs    # Request/response types
│   │   └── stream.rs   # OpenResponses-specific streaming
│   ├── anthropic/      # Anthropic Messages API
│   │   ├── mod.rs
│   │   ├── types.rs    # Messages request/response types
│   │   ├── models.rs   # Claude model profiles (real API IDs)
│   │   └── stream.rs   # Anthropic SSE streaming
│   ├── typesafe/       # TypeSafe System One API (Jev)
│   │   ├── types.rs    # Request parsing/validation, answers, errors
│   │   ├── judge.rs    # Deterministic calibrated answer synthesis
│   │   └── models.rs   # Jev model catalog and aliases
│   ├── stats.rs        # Real-time statistics tracking
│   ├── tokens.rs       # Token counting with tiktoken
│   ├── latency.rs      # Latency profile simulation
│   ├── generator.rs    # Response generators
│   ├── stream.rs       # SSE streaming engine
│   ├── responses_stream.rs # Responses API streaming
│   ├── imagegen.rs     # Self-contained placeholder PNG synthesis (encoder + font)
│   ├── image_stream.rs # Image generation streaming engine (partial images)
│   └── errors.rs       # Error injection
├── benchmarks/         # Load testing benchmarks (k6)
│   ├── run-benchmark.sh    # Main benchmark runner
│   ├── smoke-test.sh       # Quick smoke test
│   └── k6/                 # k6 test scripts
│       ├── config.js       # Shared configuration
│       ├── chat-completions.js
│       ├── endpoints.js
│       └── high-concurrency.js
└── Dockerfile          # Multi-stage build
```

## Usage

### As a CLI Tool

```bash
# Start the server
llmsim serve --port 8080

# Start with real-time stats dashboard
# Requires building with `--features tui`
llmsim serve --tui

# With a config file
llmsim serve --config config.toml

# Full options
llmsim serve \
  --port 8080 \
  --host 0.0.0.0 \
  --generator lorem \
  --target-tokens 150 \
  --tui
```

### As a Library

```rust
use llmsim::{
    openai::{ChatCompletionRequest, Message},
    generator::LoremGenerator,
    latency::LatencyProfile,
    TokenStreamBuilder,
};

// Create a latency profile
let latency = LatencyProfile::gpt5();

// Generate a response
let generator = LoremGenerator::new(100);
let response = generator.generate(&request);

// Count tokens
let tokens = llmsim::count_tokens("Hello, world!", "gpt-5").unwrap();
```

## Design Decisions

### Single Crate Structure

The project uses a single crate with both `[lib]` and `[[bin]]` targets rather than a Cargo workspace:

**Pros:**
- Simpler project structure
- Easier to maintain
- Single `Cargo.toml` to manage
- Library API exposed via `llmsim` crate
- Binary available as `llmsim` command

**Cons:**
- Less separation of concerns than a workspace

### Cargo Feature Layering

Server- and CLI-only dependencies are gated behind Cargo features so that
library consumers who only embed the core simulator modules do not pay for
them. The features form a chain, each enabling the previous one:

| Feature  | Enables module(s)              | Pulls in dependencies                |
|----------|--------------------------------|--------------------------------------|
| `tokens` | `tokens`                       | `tiktoken-rs`                        |
| `server` | `cli` (router/handlers) + `tokens` | `axum`, `tower-http` (+ axum `ws`) |
| `cli`    | binary + `server`              | `clap`, `tracing-subscriber`         |
| `tui`    | `tui` dashboard + `cli`        | `tuika`, `ratatui`                   |

`server` implies `tokens` because the handlers count tokens for usage
accounting. `cli` implies `server` because the binary's job is to run the
server. The `[[bin]]` target sets `required-features = ["cli"]`.

The default feature set is `["cli"]`, so `cargo build`, `cargo run -- serve`,
and `cargo test` behave exactly as before. Library consumers opt out with
`llmsim = { default-features = false }`, which sheds `axum`, `tower-http`,
`tiktoken-rs`, `clap`, websockets, and `tracing-subscriber`, leaving just the
core library modules (types, generators, latency, streaming, stats, scripts,
scenarios).

### CLI Subcommand Pattern

Using `llmsim serve` allows for future expansion:
- `llmsim serve` - Run the HTTP server
- `llmsim mock` (future) - Run with mock configuration
- `llmsim record` (future) - Proxy and record real API calls

### Operational Defaults

llmsim is a local development and load-testing tool, and its defaults
are tuned for that use case rather than for hardened production deployment:

- **Bind host**: defaults to `0.0.0.0` so the server is reachable from
  containers (Docker/Compose), other hosts on a LAN, and load generators
  running on a different machine without any extra configuration. Operators
  who want a hardened posture can opt in via `LLMSIM_HOST=127.0.0.1` or
  `--host 127.0.0.1`.
- **CORS**: defaults to permissive so example browser clients and ad-hoc
  fetches just work. Operators exposing llmsim outside trusted networks
  should front it with an authenticating proxy rather than relying on
  CORS as a security boundary.

The project deliberately does not flip these defaults to "secure-by-default"
values, because that would break the primary local-dev/benchmark workflows
and shift effort onto every user. Hardening is opt-in, documented, and
supported through configuration knobs (env vars, CLI flags, `config.toml`).

## API Endpoints

Provider-specific endpoints mirror their original API paths, prefixed with the provider name.
See [api-endpoints](api-endpoints.md) for the full specification.

### OpenAI Chat Completions API
- `POST /openai/v1/chat/completions` - Create a chat completion

### OpenAI Models API
- `GET /openai/v1/models` - List available models
- `GET /openai/v1/models/:model_id` - Get model details

### OpenAI Responses API
- `POST /openai/v1/responses` - Create a response (streaming and non-streaming)

See [responses-api](../apis/responses-api.md) for detailed Responses API specification.

### OpenAI Image Generation API
- `POST /openai/v1/images/generations` - Generate images (streaming and non-streaming)

Simulates the gpt-image family ("ChatGPT Images"), returning a synthetic
watermarked PNG of the requested size. See [image-generation](../apis/image-generation.md) for the
detailed specification.

### Anthropic Messages API
- `POST /anthropic/v1/messages` - Create a message (streaming and non-streaming)
- `GET /anthropic/v1/models` - List available Claude models
- `GET /anthropic/v1/models/:model_id` - Get model details

See [anthropic-api](../apis/anthropic-api.md) for detailed Anthropic API specification.

### TypeSafe System One API
- `POST /typesafe/v1/systemone` - Answer typed questions (noul, choice, score) about a state
- `GET /typesafe/v1/models` - List available Jev models and aliases

See [TypeSafe System One API Specification](../apis/typesafe-api.md) for detailed TypeSafe API specification.

### Module Organization

- **Public modules** (`openai`, `openresponses`, `anthropic`, `typesafe`, `generator`, `latency`, `stream`, `responses_stream`, `imagegen`, `image_stream`, `errors`, `stats`): Core library functionality, re-exported from `lib.rs`, always available
- **Token module** (`tokens`): Token counting behind the `tokens` feature (tiktoken-rs)
- **CLI modules** (`cli/*`): Server-specific code, HTTP handlers and configuration, behind the `server` feature
- **TUI modules** (`tui/*`): Optional terminal dashboard behind the `tui` feature, built with tuika (flexbox layout, alt-screen host, live redraw) over Ratatui widgets

### API Support

The server implements four LLM API specifications with provider-namespaced routes:

1. **OpenAI API** (`/openai/v1/...`)
   - `/openai/v1/chat/completions` - Chat completions (streaming & non-streaming)
   - `/openai/v1/models` - List available models
   - `/openai/v1/models/:model_id` - Get specific model
   - `/openai/v1/responses` - Responses API (streaming & non-streaming)

2. **OpenResponses API** (`/openresponses/v1/...`) - [openresponses.org](https://www.openresponses.org)
   - `/openresponses/v1/responses` - Create response (streaming & non-streaming)
   - Open-source specification for interoperable LLM interfaces
   - Supports text and message-based input
   - Full streaming with lifecycle events (response.created, response.output_text.delta, etc.)
   - Tool support, reasoning configuration, and metadata

3. **Anthropic API** (`/anthropic/v1/...`) - [docs.anthropic.com](https://docs.anthropic.com/en/api/messages)
   - `/anthropic/v1/messages` - Messages API (streaming & non-streaming)
   - `/anthropic/v1/models` - List available Claude models
   - `/anthropic/v1/models/:model_id` - Get specific model
   - Real Claude model IDs (`claude-opus-4-8`, ...) with dated/`-latest` aliases
   - Anthropic SSE event sequence (message_start, content_block_delta, message_stop)
   - Anthropic error envelope and scripted tool_use support

4. **TypeSafe API** (`/typesafe/v1/...`) - [docs.typesafe.ai](https://docs.typesafe.ai/api)
   - `/typesafe/v1/systemone` - System One evaluation with the Jev model
   - `/typesafe/v1/models` - List Jev models and aliases
   - Deterministic, well-formed calibrated answers; FastAPI-style 422 validation errors

### Stats Module

The `stats` module provides thread-safe metrics collection using atomic counters:

- **Request metrics**: total, active, streaming, non-streaming, per-model counts
- **Token metrics**: prompt tokens, completion tokens, total tokens
- **Error tracking**: by status code (429, 5xx, 504)
- **Latency**: average, min, max response times
- **RPS**: rolling 60-second window calculation

Stats are exposed via `/llmsim/stats` endpoint and consumed by the optional TUI dashboard.

### TUI Module

The `tui` feature enables a real-time terminal dashboard built with
[tuika](https://crates.io/crates/tuika) — a composable toolkit over
[Ratatui](https://ratatui.rs/) providing flexbox layout, an alternate-screen
host, focus, and live redraw:

- **app.rs**: tuika `AsyncRunner` host loop on the caller's Tokio runtime; the
  dashboard state is a plain local value the loop owns, with stats polled inline
  on each tick (and on manual `r` refresh)
- **ui.rs**: tuika `Flex` view tree; data panels (tables, sparklines, bar
  charts) are Ratatui widgets rendered through `RatatuiView` interop

## Model Profiles

Model specifications are sourced from [models.dev](https://models.dev) and baked into the codebase at compile time. Each model profile includes:

- **Context Window**: Maximum input token limit
- **Max Output Tokens**: Maximum response length
- **Capabilities**: Function calling, vision, JSON mode, reasoning
- **Knowledge Cutoff**: Training data cutoff date
- **Release Date**: Model availability timestamp

### OpenAI Models

The `/openai/v1/models` endpoint returns realistic model data including context windows and output limits:

```json
{
  "object": "list",
  "data": [
    {
      "id": "gpt-5",
      "object": "model",
      "created": 1754524800,
      "owned_by": "openai",
      "context_window": 400000,
      "max_output_tokens": 128000
    }
  ]
}
```

### GPT-5 / GPT-6 Family
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| gpt-5 | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5-pro | 400K | 272K | Vision, Reasoning, Tools, JSON |
| gpt-5-mini | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5-nano | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5-codex | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.1 | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.1-codex | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.1-codex-mini | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.1-codex-max | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.2 | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.2-pro | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.2-codex | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.3-codex | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.3-codex-spark | 128K | 32K | Vision, Reasoning, Tools, JSON |
| gpt-5.3-chat-latest | 128K | 16K | Vision, Tools, JSON |
| gpt-5.4 | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.4-pro | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.4-mini | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.4-nano | 400K | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.5 | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.5-pro | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.6 | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.6-sol | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.6-terra | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-5.6-luna | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6-astra | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6-sol | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6-luna | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6.1-sol | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6.1-terra | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6.2-astra | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6.2-sol | 1.05M | 128K | Vision, Reasoning, Tools, JSON |
| gpt-6.3-astra | 1.05M | 128K | Vision, Reasoning, Tools, JSON |

### O-Series Reasoning Models
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| o1 | 200K | 100K | Vision, Reasoning, Tools, JSON |
| o1-mini | 128K | 65K | Reasoning, JSON |
| o3 | 200K | 100K | Vision, Reasoning, Tools, JSON |
| o3-mini | 200K | 100K | Vision, Reasoning, Tools, JSON |
| o4-mini | 200K | 100K | Vision, Reasoning, Tools, JSON |

### GPT-4 Family
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| gpt-4o | 128K | 16K | Vision, Tools, JSON |
| gpt-4o-mini | 128K | 16K | Vision, Tools, JSON |
| gpt-4-turbo | 128K | 4K | Tools, JSON |
| gpt-4 | 8K | 8K | Tools, JSON |
| gpt-4.1 | 1M | 32K | Vision, Tools, JSON |
| gpt-4.1-mini | 1M | 32K | Vision, Tools, JSON |
| gpt-4.1-nano | 1M | 32K | Vision, Tools, JSON |

### Image Generation Models (gpt-image / "ChatGPT Images")
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| gpt-image-1 | 32K | 4160 img tokens | Vision (image in/out) |
| gpt-image-1-mini | 32K | 4160 img tokens | Vision (image in/out) |
| gpt-image-1.5 | 32K | 4160 img tokens | Vision (image in/out) |
| gpt-image-2 | 32K | 4160 img tokens | Vision (image in/out) |
| gpt-image-2.5 | 32K | 4160 img tokens | Vision (image in/out) |
| gpt-image-2.6 | 32K | 4160 img tokens | Vision (image in/out) |

### Claude Family
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| claude-3.5-sonnet | 200K | 8K | Vision, Tools, JSON |
| claude-3.7-sonnet | 200K | 64K | Vision, Reasoning, Tools, JSON |
| claude-sonnet-4 | 200K | 64K | Vision, Tools, JSON |
| claude-sonnet-4.5 | 200K | 64K | Vision, Reasoning, Tools, JSON |
| claude-sonnet-4.6 | 1M | 64K | Vision, Reasoning, Tools, JSON |
| claude-opus-4 | 200K | 64K | Vision, Tools, JSON |
| claude-opus-4.1 | 200K | 32K | Vision, Reasoning, Tools, JSON |
| claude-opus-4.5 | 200K | 64K | Vision, Reasoning, Tools, JSON |
| claude-opus-4.6 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-opus-4.7 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-opus-4.8 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-haiku-4.5 | 200K | 64K | Vision, Reasoning, Tools, JSON |
| claude-opus-5 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-opus-5.5 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-opus-5.6 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-sonnet-5 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-sonnet-5.5 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-sonnet-5.6 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-haiku-5.5 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-fable-5 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-fable-5.1 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-fable-5.2 | 1M | 128K | Vision, Reasoning, Tools, JSON |
| claude-mythos-5.2 | 1M | 128K | Vision, Reasoning, Tools, JSON |

### Gemini Family
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| gemini-2.0-flash | 1M | 8K | Vision, Tools, JSON |
| gemini-2.5-flash | 1M | 65K | Vision, Tools, JSON |
| gemini-2.5-pro | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3-pro-preview | 1M | 64K | Vision, Reasoning, Tools, JSON |
| gemini-3-flash-preview | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.1-pro-preview | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.1-flash-lite | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.5-flash | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.5-flash-lite | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.6-flash | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.7-flash | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-3.8-flash | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-4-argon | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-4-carbon | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-4-hydrogen | 1M | 65K | Vision, Reasoning, Tools, JSON |
| gemini-4-neon | 1M | 65K | Vision, Reasoning, Tools, JSON |

### DeepSeek Family
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| deepseek-chat | 128K | 8K | Tools, JSON |
| deepseek-reasoner | 128K | 128K | Reasoning, Tools, JSON |
| deepseek-v4-pro | 1M | 393K | Reasoning, Tools, JSON |
| deepseek-flash | 1M | 393K | Vision, Reasoning, Tools, JSON |
| deepseek-v4-flash | 1M | 393K | Vision, Reasoning, Tools, JSON |

### Other Providers (OpenAI-compatible)
| Model | Context | Max Output | Capabilities |
|-------|---------|------------|--------------|
| grok-4.7 | 500K | 500K | Vision, Reasoning, Tools, JSON |
| kimi-k3 | 1M | 131K | Vision, Reasoning, Tools, JSON |
| kimi-k3.1-pro | 1M | 1M | Vision, Reasoning, Tools, JSON |
| qwen3.8-max | 1M | 131K | Vision, Reasoning, Tools, JSON |
| qwen4-max | 1M | 262K | Vision, Reasoning, Tools, JSON |
| mistral-large-4 | 524K | 262K | Vision, Reasoning, Tools, JSON |
| muse-spark-1.3 | 1M | 1M | Vision, Reasoning, Tools, JSON |

### Context Window Emulation (Future)

The context window information is included to support future context window limit emulation, where requests exceeding a model's context window will return appropriate error responses.
