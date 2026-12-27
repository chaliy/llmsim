# LLMSim API Reference

LLMSim provides multiple API providers with provider-namespaced routes.

## Providers

| Provider | Base Path | Description |
|----------|-----------|-------------|
| **OpenAI** | `/openai/v1/` | OpenAI-compatible Chat Completions and Responses API |
| **OpenResponses** | `/openresponses/v1/` | [OpenResponses](https://www.openresponses.org) specification |
| **Anthropic** | `/anthropic/v1/` | [Anthropic Messages API](https://docs.anthropic.com/en/api/messages) |
| **Gemini** | `/gemini/v1beta/` | [Gemini API](https://ai.google.dev/api) (`generateContent`, streaming, embeddings) |
| **TypeSafe** | `/typesafe/v1/` | [TypeSafe System One API](https://docs.typesafe.ai/api) (Jev) |
| **Decisions** | `/openai/v1/decisions`, `/gemini/v1beta/decisions`, `/foundry/providers/microsoft/v1/systemone` | OpenAI, Gemini and Microsoft Foundry typed-judgment APIs |

## OpenAI API (`/openai/v1/...`)

### Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/openai/v1/chat/completions` | POST | Chat completions (streaming & non-streaming) |
| `/openai/v1/responses` | POST | Responses API (streaming & non-streaming) |
| `/openai/v1/responses` | WS | WebSocket mode for Responses API |
| `/openai/v1/responses/{id}` | GET, DELETE | Retrieve or delete a stored response |
| `/openai/v1/responses/{id}/cancel` | POST | Cancel a background response |
| `/openai/v1/files` | POST | Upload a file (multipart) |
| `/openai/v1/files/{id}`, `/openai/v1/files/{id}/content` | GET | File metadata, file content |
| `/openai/v1/batches` | POST, GET | Create or list batches |
| `/openai/v1/batches/{id}`, `/openai/v1/batches/{id}/cancel` | GET, POST | Retrieve or cancel a batch |
| `/openai/v1/embeddings` | POST | Embeddings |
| `/openai/v1/realtime?model=...` | GET (WebSocket) | Realtime voice sessions |
| `/openai/v1/images/generations` | POST | Image generation (streaming & non-streaming) |
| `/openai/v1/models` | GET | List available models |
| `/openai/v1/models/:id` | GET | Get model details |

### Chat Completions

```bash
curl http://localhost:8080/openai/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-5",
    "messages": [
      {"role": "system", "content": "You are a helpful assistant."},
      {"role": "user", "content": "Hello!"}
    ],
    "stream": false
  }'
```

#### Request Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `model` | string | Yes | Model ID (e.g., "gpt-5", "claude-opus-4.5") |
| `messages` | array | Yes | Array of message objects |
| `stream` | boolean | No | Enable streaming (default: false) |
| `temperature` | number | No | Sampling temperature (0-2) |
| `max_tokens` | integer | No | Maximum tokens to generate |
| `top_p` | number | No | Nucleus sampling parameter |
| `reasoning_effort` | string | No | Reasoning models only: `none`, `minimal`, `low`, `medium` (default), `high`, `xhigh`, `max` |
| `tools` | array | No | Function tools |
| `tool_choice` | string \| object | No | `required` or `{"type": "function", "function": {"name"}}` forces a call with schema-valid arguments |
| `response_format` | object | No | `{"type": "json_schema", "json_schema": {"schema"}}` returns JSON valid against the schema; `json_object` returns a JSON object |

#### Structured output and tool calls

Without a script or scenario, request controls shape the answer the way a
real model must follow them:

- `tool_choice: "required"` (or a named function) answers with one tool call
  whose arguments validate against the tool's `parameters` schema,
  `finish_reason: "tool_calls"`.
- `response_format` `json_schema` answers with JSON valid against the schema
  (types, `required`, `enum`, `const`, `anyOf`, local `$ref`, string formats,
  numeric and length bounds), streamed or not.
- With `[response] auto_tool_calls = true`, a request that offers tools and
  ends with a user message gets a tool call even with `tool_choice: "auto"`;
  once the tool result comes back the model answers in text. Off by default.

Values are deterministic for the same last message, so tests can assert on
them. The Responses API honours `text.format` `json_schema` the same way, and
Anthropic Messages honour `tool_choice` (`any`, `tool`) and
`output_config.format` `json_schema`.

#### Reasoning tokens

For OpenAI reasoning models (o-series, GPT-5.x, GPT-6.x) the simulated hidden
reasoning is billed inside `usage.completion_tokens` and broken out the same
way the real API does. The amount scales with `reasoning_effort`:

```json
"usage": {
  "prompt_tokens": 12,
  "completion_tokens": 120,
  "total_tokens": 132,
  "completion_tokens_details": {"reasoning_tokens": 90}
}
```

Non-reasoning models omit `completion_tokens_details`.

#### Multimodal (image) input

A message's `content` may be a plain string or an array of content parts, matching the OpenAI Chat Completions format:

```bash
curl http://localhost:8080/openai/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-4o",
    "messages": [
      {"role": "user", "content": [
        {"type": "text", "text": "What is in this image?"},
        {"type": "image_url", "image_url": {"url": "https://example.com/cat.png", "detail": "auto"}}
      ]}
    ]
  }'
```

Image parts require a vision-capable model. Sending an `image_url` part to a model whose profile reports no vision support (e.g. `gpt-4`) returns `400 invalid_request_error`. Custom model ids with no profile are accepted.

Images add an approximate cost to `usage` (`prompt_tokens`): `detail: "low"` adds 85 tokens, otherwise (`"high"`/`"auto"`/unset) 765 tokens. The simulator does not fetch or decode image bytes, so the cost is estimated from `detail` rather than pixel dimensions, and image content does not affect the generated output text. The same accounting applies to image inputs on `/openai/v1/responses` and `/openresponses/v1/responses`.

#### Response

```json
{
  "id": "chatcmpl-abc123",
  "object": "chat.completion",
  "created": 1234567890,
  "model": "gpt-5",
  "choices": [
    {
      "index": 0,
      "message": {
        "role": "assistant",
        "content": "Hello! How can I help you today?"
      },
      "finish_reason": "stop"
    }
  ],
  "usage": {
    "prompt_tokens": 10,
    "completion_tokens": 20,
    "total_tokens": 30
  }
}
```

### Responses API

```bash
curl http://localhost:8080/openai/v1/responses \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-5",
    "input": "What is the capital of France?",
    "stream": false
  }'
```

#### Stored responses and continuation

Completed HTTP responses are stored by default, including responses delivered
over SSE. Retrieve or delete them at `/openai/v1/responses/{id}`. Use
`previous_response_id` to continue an ordinary response with only new input,
such as one or more `function_call_output` items. LLMSim supplies the previous
input and output. Send top-level `instructions` on each request that needs them.

`store: false` skips storage for the current response. You can still continue
from a stored parent on that request. A missing, deleted, or evicted parent
returns HTTP 404 with code `previous_response_not_found`. The process keeps
up to 1,000 ordinary responses or 32 MiB of response and history JSON, evicts
oldest entries first, and skips entries larger than the budget.

For requests running as background jobs, see [Background Responses](#background-responses).

#### Reasoning (Thinking) Emulation

For reasoning models (o-series and GPT-5 family), LLMSim emulates the `reasoning` output item with optional summary text. Pass a `reasoning` configuration to control effort and summary:

```bash
curl http://localhost:8080/openai/v1/responses \
  -H "Content-Type: application/json" \
  -d '{
    "model": "o3",
    "input": "What is 2+2?",
    "reasoning": {
      "effort": "medium",
      "summary": "auto"
    }
  }'
```

The response includes a `reasoning` output item before the `message`:

```json
{
  "output": [
    {
      "type": "reasoning",
      "id": "rs_abc123",
      "status": "completed",
      "summary": [{"type": "summary_text", "text": "The model considered..."}]
    },
    {
      "type": "message",
      "id": "msg_xyz789",
      "role": "assistant",
      "status": "completed",
      "content": [{"type": "output_text", "text": "2 + 2 = 4."}]
    }
  ],
  "usage": {
    "input_tokens": 5,
    "output_tokens": 8,
    "total_tokens": 37,
    "output_tokens_details": {"reasoning_tokens": 24}
  }
}
```

| Parameter | Values | Description |
|-----------|--------|-------------|
| `reasoning.effort` | `none`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max` | Controls reasoning token count |
| `reasoning.summary` | `auto`, `concise`, `detailed` | Controls summary text generation |

When streaming, additional SSE events are emitted for the reasoning item (`response.reasoning_summary_text.delta`, etc.) before the message text deltas.

### WebSocket Mode

The Responses API also supports WebSocket transport for persistent connections, ideal for multi-turn agentic workflows with many tool calls.

**Connect:**
```
ws://localhost:8080/openai/v1/responses
```

**Send a `response.create` event (flat format, used by the OpenAI SDK):**
```json
{
  "type": "response.create",
  "model": "gpt-5",
  "input": [{"role": "user", "content": "Hello!"}]
}
```

The server sends back the same streaming events as the SSE format, but as plain JSON text frames (no `event:`/`data:` envelope).

**Multi-turn continuations:**
```json
{
  "type": "response.create",
  "model": "gpt-5",
  "input": [{"role": "user", "content": "Follow up question"}],
  "previous_response_id": "resp_abc123"
}
```

The most recent completed response is cached per connection. If `previous_response_id` doesn't match the cached response, a `previous_response_not_found` error is returned.

**Connection behavior:**
- Sequential execution (one response at a time per connection)
- 60-minute connection limit
- Supports `generate: false` for warmup requests

**Python example:**
```bash
uv run examples/openai_websocket_client.py
```

### List Models

```bash
curl http://localhost:8080/openai/v1/models
```

### Get Model

```bash
curl http://localhost:8080/openai/v1/models/gpt-5
```

### Realtime

`ws://localhost:8080/openai/v1/realtime?model=gpt-realtime` simulates the
Realtime API: the client streams PCM16 audio (24 kHz mono, base64) and gets
spoken answers back as events.

- Events follow the GA API (`session.update`, `input_audio_buffer.append` /
  `commit` / `clear`, `conversation.item.create`, `response.create` /
  `cancel`; `response.output_audio.delta`,
  `response.output_audio_transcript.delta`, `response.done`, ...). Send
  `OpenAI-Beta: realtime=v1` for the beta names (`response.audio.delta`,
  `conversation.item.created`) and session shape.
- Server VAD runs on the audio you send: speech starts when 20 ms frames get
  loud (scaled by `threshold`), and `silence_duration_ms` of quiet ends the
  turn, commits it and answers (`create_response`). Speaking during an
  answer cancels it (`interrupt_response`). Set `turn_detection` to `null`
  for manual `commit` + `response.create`.
- Answers are lorem words with a quiet tone, 400 ms of audio per word, or
  text with `output_modalities: ["text"]`. `tool_choice: "required"` (or a
  named function) returns a `function_call` item.
- `input_audio_transcription` / `audio.input.transcription` adds
  `conversation.item.input_audio_transcription.completed`.
- Usage: input audio 10 tokens/s, output audio 20 tokens/s, text through the
  tokenizer. Errors match the API (`input_audio_buffer_commit_empty`,
  `conversation_already_has_active_response`, `response_cancel_not_active`).

### Background Responses

`"background": true` on `POST /openai/v1/responses` returns at once with
`status: "queued"`. Poll `GET /openai/v1/responses/{id}`: it reports
`in_progress` until the model would have finished (its latency profile over
the output), then the full response. `POST .../cancel` before then gives
`cancelled`; `DELETE` removes it. `store: false` with `background` is a 400.

### Batches

Upload a JSONL file (`purpose=batch`), create a batch, poll it, download the
output file:

```bash
curl http://localhost:8080/openai/v1/files -F purpose=batch -F file=@requests.jsonl
curl http://localhost:8080/openai/v1/batches -H "Content-Type: application/json" \
  -d '{"input_file_id": "file-...", "endpoint": "/v1/chat/completions", "completion_window": "24h"}'
curl http://localhost:8080/openai/v1/batches/batch_...
curl http://localhost:8080/openai/v1/files/file-.../content   # output_file_id
```

- Endpoints: `/v1/chat/completions`, `/v1/responses`, `/v1/embeddings`. Each
  line runs exactly as the synchronous endpoint would (scenarios and forced
  tools included).
- Status: `validating`, `in_progress`, then `completed` after `[batch]
  completion_ms` (default 2000). Lines that fail (non-200) go to
  `error_file_id`; invalid JSON or a mismatched `url` fails the whole batch
  with `errors`.
- `POST /openai/v1/batches/{id}/cancel` before completion gives `cancelled`.

### Embeddings

Deterministic vectors for `text-embedding-3-small` (1536 dims),
`text-embedding-3-large` (3072) and `text-embedding-ada-002` (1536). Texts that
share words get similar vectors (each word has a fixed direction), so
retrieval, ranking and dedup code sees meaningful cosine similarity; the same
text always returns the same vector.

```bash
curl http://localhost:8080/openai/v1/embeddings \
  -H "Content-Type: application/json" \
  -d '{"model": "text-embedding-3-small", "input": ["refund policy", "kubernetes"]}'
# {"object": "list", "model": "text-embedding-3-small",
#  "data": [{"object": "embedding", "index": 0, "embedding": [0.012, ...]}, ...],
#  "usage": {"prompt_tokens": 4, "total_tokens": 4}}
```

- `input`: a string, an array of strings, a token array, or an array of token
  arrays.
- `dimensions` (v3 models): a shorter vector that is the renormalized prefix of
  the full one, as on OpenAI. `text-embedding-ada-002` rejects it.
- `encoding_format: "base64"`: little-endian float32 bytes, base64-encoded.
- Limits as on OpenAI: 8192 tokens per input, 2048 inputs and 300,000 tokens
  per request; empty inputs are rejected.
- Latency: about 120 ms plus 2 µs per input token (the `instant` profile makes
  it immediate). Unknown model ids get the `text-embedding-3-small` shape
  unless `[validation] strict_models` is on.

### Image Generation

Simulates the gpt-image family ("ChatGPT Images"). Returns a synthetic PNG of
the requested size that renders the prompt text and a "LLMSIM SIMULATED IMAGE"
watermark — no real model runs. Works with the official SDKs
(`client.images.generate(...)`).

```bash
curl http://localhost:8080/openai/v1/images/generations \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-image-1",
    "prompt": "a cat riding a bicycle",
    "size": "1024x1024",
    "quality": "low"
  }'
```

#### Request Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `prompt` | string | (required) | Text description of the image |
| `model` | string | `gpt-image-1` | `gpt-image-1`, `gpt-image-1-mini`, `gpt-image-1.5` |
| `n` | integer | `1` | Number of images (1–10) |
| `size` | string | `1024x1024` | `1024x1024`, `1536x1024`, `1024x1536`, or `auto` |
| `quality` | string | `high` | `low`, `medium`, `high`, `auto` |
| `output_format` | string | `png` | `png`, `jpeg`, `webp` (echoed back) |
| `background` | string | `opaque` | `transparent`, `opaque`, `auto` |
| `stream` | boolean | `false` | Stream partial images via SSE |
| `partial_images` | integer | `0` | Progressive preview frames (0–3) |

#### Response

```json
{
  "created": 1750000000,
  "data": [{ "b64_json": "<base64 PNG>" }],
  "usage": {
    "input_tokens": 8,
    "output_tokens": 272,
    "total_tokens": 280,
    "input_tokens_details": { "text_tokens": 8, "image_tokens": 0 }
  },
  "size": "1024x1024",
  "quality": "low",
  "output_format": "png",
  "background": "opaque"
}
```

#### Streaming

With `"stream": true` and `"partial_images": N`, the server emits SSE events:
`image_generation.partial_image` frames (progressively sharper previews) followed
by a final `image_generation.completed` event carrying the full image and usage.

```bash
curl http://localhost:8080/openai/v1/images/generations \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-image-1",
    "prompt": "sunset over mountains",
    "stream": true,
    "partial_images": 3
  }'
```

Generation latency scales with quality and image size and is anchored to the
configured latency profile; the `instant`/`fast` profiles make it effectively
immediate for tests and load runs.

See [`knowledge/apis/image-generation.md`](../knowledge/apis/image-generation.md) for the full
specification.

## OpenResponses API (`/openresponses/v1/...`)

[OpenResponses](https://www.openresponses.org) is an open-source specification for building multi-provider, interoperable LLM interfaces.

### Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/openresponses/v1/responses` | POST | Create response (streaming & non-streaming) |

### Create Response

#### Text Input

```bash
curl http://localhost:8080/openresponses/v1/responses \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-5",
    "input": "What is the capital of France?",
    "stream": false
  }'
```

#### Message-based Input

```bash
curl http://localhost:8080/openresponses/v1/responses \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-5",
    "input": [
      {"role": "system", "content": "You are a helpful assistant."},
      {"role": "user", "content": "Hello!"}
    ],
    "stream": false
  }'
```

#### Request Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `model` | string | Yes | Model ID |
| `input` | string or array | Yes | Text or array of messages |
| `stream` | boolean | No | Enable streaming (default: false) |
| `temperature` | number | No | Sampling temperature |
| `max_output_tokens` | integer | No | Maximum tokens to generate |
| `top_p` | number | No | Nucleus sampling parameter |
| `tools` | array | No | Tool definitions |
| `reasoning` | object | No | Reasoning configuration (for o-series) |
| `metadata` | object | No | Custom metadata |

#### Response

```json
{
  "id": "resp_abc123",
  "object": "response",
  "created_at": 1234567890,
  "completed_at": 1234567891,
  "model": "gpt-5",
  "status": "completed",
  "output": [
    {
      "type": "message",
      "id": "msg_xyz789",
      "role": "assistant",
      "content": [
        {
          "type": "output_text",
          "text": "The capital of France is Paris."
        }
      ],
      "status": "completed"
    }
  ],
  "usage": {
    "input_tokens": 10,
    "output_tokens": 15,
    "total_tokens": 25
  }
}
```

### Streaming

When `stream: true`, the response is sent as Server-Sent Events (SSE):

```bash
curl http://localhost:8080/openresponses/v1/responses \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gpt-5",
    "input": "Tell me a story",
    "stream": true
  }'
```

#### Stream Events

| Event Type | Description |
|------------|-------------|
| `response.created` | Response object created |
| `response.in_progress` | Response generation started |
| `response.output_item.added` | New output item added |
| `response.reasoning_summary_part.added` | Reasoning summary part added (reasoning models) |
| `response.reasoning_summary_text.delta` | Reasoning summary text chunk (reasoning models) |
| `response.reasoning_summary_text.done` | Reasoning summary text complete (reasoning models) |
| `response.reasoning_summary_part.done` | Reasoning summary part complete (reasoning models) |
| `response.content_part.added` | New content part added |
| `response.output_text.delta` | Text chunk (content delta) |
| `response.output_text.done` | Text generation complete |
| `response.content_part.done` | Content part complete |
| `response.output_item.done` | Output item complete |
| `response.completed` | Response complete with usage |

### Reasoning Configuration

For o-series models (o3, o4), you can configure reasoning:

```bash
curl http://localhost:8080/openresponses/v1/responses \
  -H "Content-Type: application/json" \
  -d '{
    "model": "o3",
    "input": "Solve this complex problem",
    "reasoning": {
      "effort": "high",
      "summary": "detailed"
    }
  }'
```

## Anthropic API (`/anthropic/v1/...`)

Simulates the [Anthropic Messages API](https://docs.anthropic.com/en/api/messages).
When using an Anthropic SDK, set the base URL to `http://localhost:8080/anthropic`.

### Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/anthropic/v1/messages` | POST | Messages API (streaming & non-streaming) |
| `/anthropic/v1/models` | GET | List available Claude models |
| `/anthropic/v1/models/:id` | GET | Get model details |

### Messages

```bash
curl http://localhost:8080/anthropic/v1/messages \
  -H "content-type: application/json" \
  -H "x-api-key: not-needed" \
  -H "anthropic-version: 2023-06-01" \
  -d '{
    "model": "claude-opus-4-8",
    "max_tokens": 64,
    "system": "You are a helpful assistant.",
    "messages": [{"role": "user", "content": "What is the capital of France?"}]
  }'
```

#### Request Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `model` | string | yes | Anthropic model ID (e.g. `claude-opus-4-8`) |
| `max_tokens` | integer | yes | Maximum tokens to generate |
| `messages` | array | yes | Conversation turns (`user`/`assistant`); content is a string or content blocks |
| `system` | string \| array | no | System prompt |
| `temperature` | number | no | |
| `top_p` | number | no | |
| `top_k` | integer | no | |
| `stop_sequences` | array | no | |
| `stream` | boolean | no | Stream Server-Sent Events |
| `tools` | array | no | Tool definitions |
| `tool_choice` | object | no | `{"type": "any"}` or `{"type": "tool", "name"}` forces a `tool_use` block with schema-valid `input`; streamed as `input_json_delta` |
| `metadata` | object | no | E.g. `{"user_id": "..."}` |
| `thinking` | object | no | `{"type": "adaptive"}` (or `"enabled"` + `budget_tokens` on older models, `"disabled"`), optional `display`: `"summarized"` / `"omitted"` |
| `output_config` | object | no | `{"effort": "low" \| "medium" \| "high" \| "xhigh" \| "max"}`; `format: {"type": "json_schema", "schema"}` returns schema-valid JSON text |

#### Extended thinking

Claude 5.x and Fable models (`claude-opus-5-5`, `claude-sonnet-5-5`,
`claude-haiku-5-5`, `claude-fable-5-1`, ...) think on every request, so their
responses start with a `thinking` block before the `text` block. Other models
add one only when you send `thinking: {"type": "adaptive"}` (or `"enabled"`
with `budget_tokens` on pre-4.7 models). The thinking text is empty by default
on Opus 4.7+ and 5.x models; send `"display": "summarized"` to get a short
synthetic summary. Thinking tokens are counted in `usage.output_tokens` and
grow with `output_config.effort`.

```json
{
  "content": [
    {"type": "thinking", "thinking": "", "signature": "EqX9..."},
    {"type": "text", "text": "The capital of France is Paris."}
  ],
  "usage": {"input_tokens": 10, "output_tokens": 35}
}
```

Configurations the real API rejects return `400 invalid_request_error`, e.g.
`budget_tokens` on Opus 4.7+ / 5.x / Fable, `{"type": "disabled"}` on Fable,
Opus 5.5 and Sonnet 5.5, or an unknown `effort`. Scripted responses never
include a thinking block.

#### Response

```json
{
  "id": "msg_abc123",
  "type": "message",
  "role": "assistant",
  "model": "claude-opus-4-8",
  "content": [{"type": "text", "text": "The capital of France is Paris."}],
  "stop_reason": "end_turn",
  "stop_sequence": null,
  "usage": {"input_tokens": 10, "output_tokens": 8}
}
```

### Streaming

When `stream: true`, the response is the Anthropic Server-Sent Event sequence.
Each event carries an explicit `event:` line, and the stream ends after
`message_stop` with **no** `[DONE]` sentinel.

```bash
curl -N http://localhost:8080/anthropic/v1/messages \
  -H "content-type: application/json" \
  -d '{
    "model": "claude-haiku-4-5",
    "max_tokens": 64,
    "stream": true,
    "messages": [{"role": "user", "content": "Tell me a story"}]
  }'
```

#### Stream Events

| Event Type | Description |
|------------|-------------|
| `message_start` | Message object created (seeds `usage.input_tokens`) |
| `content_block_start` | Content block opened (`thinking` at `index` 0 when present, then `text`) |
| `ping` | Keep-alive |
| `content_block_delta` | `text_delta` chunk, or `thinking_delta` / `signature_delta` for the thinking block |
| `content_block_stop` | Content block complete |
| `message_delta` | Final `stop_reason` + cumulative `usage.output_tokens` |
| `message_stop` | Stream complete |

### Count Tokens

```bash
curl http://localhost:8080/anthropic/v1/messages/count_tokens \
  -H "content-type: application/json" \
  -d '{
    "model": "claude-opus-5-5",
    "messages": [{"role": "user", "content": "How many tokens is this?"}]
  }'
# {"input_tokens": 16}
```

The count equals the `usage.input_tokens` a Messages request with the same
`system` and `messages` would report.

### Message Batches

```bash
curl http://localhost:8080/anthropic/v1/messages/batches -H "content-type: application/json" \
  -d '{"requests": [{"custom_id": "a", "params": {"model": "claude-opus-5-5",
       "max_tokens": 256, "messages": [{"role": "user", "content": "hi"}]}}]}'
```

`processing_status` is `in_progress` until `[batch] completion_ms` passes, then
`ended` with `request_counts` and a `results_url`
(`/anthropic/v1/messages/batches/{id}/results`, JSONL of `succeeded` /
`errored` results by `custom_id`). Cancel before then and every request is
`canceled`. `custom_id` must match `^[a-zA-Z0-9_-]{1,64}$` and be unique.
List, retrieve and delete (ended batches only) work as on the real API.

### List Models

```bash
curl http://localhost:8080/anthropic/v1/models
```

### Get Model

```bash
curl http://localhost:8080/anthropic/v1/models/claude-opus-4-8
```

### Errors

Errors use the Anthropic error envelope:

```json
{"type": "error", "error": {"type": "rate_limit_error", "message": "..."}}
```

## Gemini API (`/gemini/v1beta/...`)

Simulates Google's Gemini API. Point the Google Gen AI SDK at
`http://localhost:8080/gemini` (`http_options={"base_url": ...}`).

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/gemini/v1beta/models/{model}:generateContent` | POST | Generate content |
| `/gemini/v1beta/models/{model}:streamGenerateContent` | POST | Stream (`?alt=sse` for SSE, otherwise a JSON array) |
| `/gemini/v1beta/models/{model}:countTokens` | POST | Count tokens (`contents` or `generateContentRequest`) |
| `/gemini/v1beta/models/{model}:embedContent` | POST | Embed one content |
| `/gemini/v1beta/models/{model}:batchEmbedContents` | POST | Embed several |
| `/gemini/v1beta/models`, `/gemini/v1beta/models/{model}` | GET | Models in Google's shape |

```bash
curl "http://localhost:8080/gemini/v1beta/models/gemini-2.5-flash:generateContent" \
  -H "Content-Type: application/json" \
  -d '{"contents": [{"role": "user", "parts": [{"text": "Hello"}]}]}'
# {"candidates": [{"content": {"role": "model", "parts": [{"text": "..."}]},
#   "finishReason": "STOP", "index": 0}],
#  "usageMetadata": {"promptTokenCount": 3, "candidatesTokenCount": 100,
#   "thoughtsTokenCount": 200, "totalTokenCount": 303, ...},
#  "modelVersion": "gemini-2.5-flash", "responseId": "..."}
```

- Field names in camelCase or snake_case.
- Thinking: 2.5 (not Flash-Lite), 3.x and 4.x models think by default and
  bill `thoughtsTokenCount`. `thinkingConfig.thinkingBudget: 0` turns it off
  (a 400 on Pro), `thinkingLevel` scales it, `includeThoughts` adds a
  `thought: true` part. Thinking counts against `maxOutputTokens`: a small cap
  gives `finishReason: MAX_TOKENS` and no parts, as on the real API.
- Tools: `toolConfig.functionCallingConfig.mode: ANY` (optionally with
  `allowedFunctionNames`) returns a `functionCall` with schema-valid `args`;
  thinking models add a `thoughtSignature`.
- `responseMimeType: application/json` with `responseSchema` (upper-case
  OpenAPI types) or `responseJsonSchema` returns schema-valid JSON.
- Implicit caching: a repeated prefix of 1024+ tokens (4096 on Pro) reports
  `cachedContentTokenCount`.
- Scenarios play here too: `functionCall` parts carry the `call_llmsim_...`
  `id`; send it back in `functionResponse.id`.
- Embeddings: `gemini-embedding-001` (3072, `outputDimensionality` 128-3072,
  shortened vectors not renormalized, as Google documents) and
  `text-embedding-004` (768).
- Errors use Google's envelope:
  `{"error": {"code": 400, "message": "...", "status": "INVALID_ARGUMENT"}}`.

## TypeSafe API (`/typesafe/v1/...`)

Simulates TypeSafe's [System One API](https://docs.typesafe.ai/api) with the
Jev model. Instead of generating text, System One answers typed questions about
a `state` with calibrated probabilities. Point the official `typesafe-sdk`
clients at `http://localhost:8080/typesafe` (or set
`TYPESAFE_BASE_URL=http://localhost:8080/typesafe`).

### Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/typesafe/v1/systemone` | POST | Answer noul, choice, and score questions |
| `/typesafe/v1/models` | GET | List Jev models and aliases |

### System One

```bash
curl -X POST http://localhost:8080/typesafe/v1/systemone \
  -H "Content-Type: application/json" \
  -d '{
    "state": "Help! My payouts have been failing for 3 days.",
    "model": "jev-latest",
    "questions": {
      "is_urgent": {"type": "noul", "instructions": "Does this convey urgency?"},
      "team": {"type": "choice", "criteria": {"billing": "Payments", "technical": "Bugs"}},
      "severity": {"type": "score", "criteria": ["low", "medium", "high"]}
    }
  }'
```

#### Question Types

| `type` | `criteria` | Answer fields |
|--------|-----------|---------------|
| `noul` | optional `{"true": ..., "false": ...}` | `noul`: probability of yes (0–1) |
| `choice` | option → description (or `null`), 1–255 options | `choice`, `probabilities`, `confidence` |
| `score` | ordered level descriptions, 1–10 levels | `score`, `legend`, `probabilities`, `confidence` |

`state` and `instructions` may be a string, an object, or an array.

#### Response

```json
{
  "model": "jev-1.14.0",
  "answers": {
    "is_urgent": {"type": "noul", "noul": 0.95},
    "team": {"type": "choice", "choice": "billing", "confidence": 0.62,
             "probabilities": {"billing": 0.81, "technical": 0.19}},
    "severity": {"type": "score", "score": 1.4, "confidence": 0.31,
                 "legend": {"0": "low", "1": "medium", "2": "high"},
                 "probabilities": {"0": 0.2, "1": 0.2, "2": 0.6}}
  },
  "usage": {"input_tokens": 88, "output_tokens": 60}
}
```

Answers are deterministic: the same state and question always get the same
answer, so tests can assert on thresholds and routing. Probabilities always sum
to 1, and `choice` is always the most likely option. Aliases (`jev-latest`,
`jev-preview`) resolve to `jev-1.14.0` in `model`; other model names are echoed.

### List Models

```bash
curl http://localhost:8080/typesafe/v1/models
# {"models": [{"name": "jev-latest", "description": "...", "release_date": "2026-09-17"}, ...]}
```

### Errors

Invalid requests return `422` with FastAPI validation details:

```json
{"detail": [{"type": "missing", "loc": ["body", "state"], "msg": "Field required", "input": {...}}]}
```

Other errors (including injected ones) use TypeSafe's envelope:

```json
{"detail": {"error_type": "rate_limit_error", "message": "..."}}
```

## Decisions APIs

Typed judgments from other providers, answered by the same engine as System
One: the same input and question always get the same answer.

| Endpoint | Provider shape | Default model |
|----------|----------------|---------------|
| `POST /openai/v1/decisions` | OpenAI Decisions API | `gpt-6-luna` |
| `POST /gemini/v1beta/decisions` | Gemini Decisions API | `gemini-decision-1` |
| `POST /foundry/providers/microsoft/v1/systemone` | System One at a Foundry resource root (base URL `{llmsim}/foundry`) | echoes the deployment |

### OpenAI

```bash
curl http://localhost:8080/openai/v1/decisions -H 'content-type: application/json' -d '{
  "model": "gpt-6-luna",
  "input": "My payment failed twice today.",
  "questions": [
    {"type": "predicate", "name": "urgent", "instructions": "Is it urgent?"},
    {"type": "choice", "name": "team", "instructions": "Which team?",
     "choices": [{"value": "billing"}, {"value": "technical"}]},
    {"type": "score", "name": "priority", "instructions": "Priority?",
     "levels": [{"label": "Routine"}, {"label": "Important"}, {"label": "Urgent"}]}
  ]
}'
# {"model": "gpt-6-luna", "answers": [
#   {"type": "predicate", "name": "urgent", "probability": 0.81},
#   {"type": "choice", "name": "team", "choice": "billing", "confidence": 0.4,
#    "probabilities": [{"value": "billing", "probability": 0.83}, ...]},
#   {"type": "score", "name": "priority", "score": 1.4, "confidence": 0.3,
#    "probabilities": [{"value": 0, "probability": 0.2}, ...]}],
#  "usage": {"input_tokens": 61, "output_tokens": 60}}
```

Limits match the live API: up to 24 questions, unique names, at least two
choices, 2 to 10 score levels. Put `[[llmsim:refuse]]` in `input` to get a
`refusal` answer for every question.

### Gemini

Questions are keyed (`[A-Za-z0-9_-]{1,64}`) and use System One's primitives
with Google's criteria: `noul` takes `true_description`/`false_description`,
`choice` maps options to descriptions, `score` lists levels. `input` may be a
string or Content parts (`text`, `image`, `audio`, `video`, `document`). The
response has `answers` under the same keys and `usage.total_input_tokens`.
Errors use Google's `{"error": {"code", "message", "status"}}` envelope.

## LLMSim Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Health check |
| `/llmsim/stats` | GET | Real-time server statistics |
| `/llmsim/calls` | GET | Recent generation requests, when call logging is enabled |
| `/llmsim/calls/reset` | POST | Clear recorded calls and restart scenario attempt counts |

### Health Check

```bash
curl http://localhost:8080/health
```

### Server Statistics

```bash
curl http://localhost:8080/llmsim/stats
```

#### Response

```json
{
  "uptime_secs": 3600,
  "total_requests": 15000,
  "active_requests": 5,
  "streaming_requests": 12000,
  "non_streaming_requests": 3000,
  "prompt_tokens": 500000,
  "completion_tokens": 1500000,
  "total_tokens": 2000000,
  "total_errors": 150,
  "rate_limit_errors": 100,
  "server_errors": 30,
  "timeout_errors": 20,
  "requests_per_second": 4.2,
  "avg_latency_ms": 245.5,
  "min_latency_ms": 50.0,
  "max_latency_ms": 2500.0,
  "model_requests": {
    "gpt-5": 10000,
    "gpt-4o": 5000
  }
}
```

### Call log

Enable the test log on a loopback server:

```toml
[server]
host = "127.0.0.1"
call_log = true
```

`GET /llmsim/calls` returns an array of the last 500 recorded HTTP generation
requests, oldest entry first. It covers OpenAI
Chat Completions and Responses, OpenResponses, Anthropic Messages, and Gemini
GenerateContent. Each entry includes `path`, HTTP `status`, and the
`scenario`, zero-based `step`, and zero-based `attempt` when available.
`body` contains the submitted JSON, including prompts and tool arguments,
when read in full and within 16 KiB. Larger bodies have `body: null` and
`body_truncated: true`. The log omits the request headers, URL query, and
response body. For SSE, the HTTP status describes the headers, so assert
stream completion in the SDK.

`POST /llmsim/calls/reset` returns 204 and clears the log and the scenario
attempt counters. Call it between tests after requests have finished. Use
a fresh server per worker for independent reset and retry assertions.

The controls are available to local HTTP clients using a loopback host
and no `Origin` header. See the [TypeScript tool-loop example](../examples/node/agent_tool_loop.ts).

## Supported Models

| Family | Models |
|--------|--------|
| GPT-5 | gpt-5, gpt-5-pro, gpt-5-mini, gpt-5-nano, gpt-5-codex, gpt-5.1, gpt-5.2, gpt-5.3-codex, gpt-5.3-codex-spark, gpt-5.3-chat-latest, gpt-5.4, gpt-5.4-pro, gpt-5.4-mini, gpt-5.4-nano, gpt-5.5, gpt-5.5-pro, gpt-5.6, gpt-5.6-sol, gpt-5.6-terra, gpt-5.6-luna |
| GPT-6 | gpt-6-astra, gpt-6-sol, gpt-6-luna, gpt-6.1-sol, gpt-6.1-terra, gpt-6.2-astra, gpt-6.2-sol, gpt-6.3-astra |
| O-Series | o1, o1-mini, o3, o3-mini, o4-mini |
| GPT-4 | gpt-4, gpt-4-turbo, gpt-4o, gpt-4o-mini, gpt-4.1, gpt-4.1-mini, gpt-4.1-nano |
| Claude | claude-3.5-sonnet, claude-3.7-sonnet, claude-sonnet-4, claude-sonnet-4.5, claude-sonnet-4.6, claude-opus-4, claude-opus-4.1, claude-opus-4.5, claude-opus-4.6, claude-opus-4.7, claude-opus-4.8, claude-haiku-4.5, claude-opus-5, claude-opus-5.5, claude-opus-5.6, claude-sonnet-5, claude-sonnet-5.5, claude-sonnet-5.6, claude-haiku-5.5, claude-fable-5, claude-fable-5.1, claude-fable-5.2, claude-mythos-5.2 |
| Gemini | gemini-2.0-flash, gemini-2.5-flash, gemini-2.5-pro, gemini-3-pro-preview, gemini-3-flash-preview, gemini-3.1-pro-preview, gemini-3.1-flash-lite, gemini-3.5-flash, gemini-3.5-flash-lite, gemini-3.6-flash, gemini-3.7-flash, gemini-3.8-flash, gemini-4-argon, gemini-4-carbon, gemini-4-hydrogen, gemini-4-neon |
| DeepSeek | deepseek-chat, deepseek-reasoner, deepseek-v4-pro, deepseek-flash, deepseek-v4-flash |
| Other | grok-4.7, kimi-k3, kimi-k3.1-pro, qwen3.8-max, qwen4-max, mistral-large-4, muse-spark-1.3 |
| Image | gpt-image-1, gpt-image-1-mini, gpt-image-1.5, gpt-image-2, gpt-image-2.5, gpt-image-2.6 |
| TypeSafe | jev-latest, jev-preview, jev-1.14.0, jev-1.13.0 |

## Scripted Mode

For agent scenario tests, llmsim can replay a deterministic
multi-turn script (text, tool calls, mixed turns, errors) instead of
running a generator. Enable it in your config:

```toml
[response]
script_path = "/path/to/script.json"
```

The script JSON has an `on_exhausted` policy (`repeat_last` /
`error` / `loop`) and a `turns` array. Example:

```json
{
  "on_exhausted": "error",
  "turns": [
    {"type": "tool_calls", "calls": [
      {"name": "bash", "arguments": {"command": "ls"}}
    ]},
    {"type": "assistant", "text": "done"}
  ]
}
```

See [`knowledge/simulation/scripted-mode.md`](../knowledge/simulation/scripted-mode.md) for the
full format, turn variants (`assistant` / `tool_calls` / `mixed` /
`error`), and per-endpoint coverage. Example script and clients live
in [`examples/scripted_demo/`](../examples/scripted_demo/).

## Error Responses

Errors follow OpenAI/OpenResponses format:

```json
{
  "error": {
    "message": "Rate limit exceeded. Please retry after some time.",
    "type": "rate_limit_error",
    "code": "rate_limit_exceeded"
  }
}
```

### Error Codes

| Status | Type | Description |
|--------|------|-------------|
| 429 | `rate_limit_error` | Rate limit exceeded |
| 500 | `server_error` | Internal server error |
| 503 | `server_error` | Service unavailable |
| 504 | `timeout_error` | Gateway timeout |
| 529 | `overloaded_error` | Overload burst (Anthropic and TypeSafe shapes) |

### Rate Limits

Set per-key limits to get real RPM/TPM behaviour (keys come from
`Authorization`, `x-api-key` or `x-goog-api-key`):

```toml
[rate_limits]
requests_per_minute = 500
tokens_per_minute = 200000
```

Tokens are charged on arrival as an estimate of the prompt plus the
requested output cap (`max_tokens`, `max_completion_tokens` or
`max_output_tokens`; 1000 when absent), and refill continuously over a
minute. Every generation response then carries the provider's headers:

- OpenAI-shaped endpoints: `x-ratelimit-limit-requests`,
  `x-ratelimit-remaining-requests`, `x-ratelimit-reset-requests` (`6m0s`
  style) and the same three for `tokens`.
- Anthropic: `anthropic-ratelimit-requests-*`, `anthropic-ratelimit-tokens-*`
  and `anthropic-ratelimit-input-tokens-*` with RFC 3339 reset times.

An exhausted key gets 429 with `retry-after` (seconds) and `retry-after-ms`.

### Overload Bursts

`[errors] overload_burst_rate` is the chance per request that a burst
starts; for `overload_burst_ms` every generation request then fails, 529
`overloaded_error` on Anthropic and TypeSafe, 503 elsewhere, with
`retry-after` set to the time left. Incidents arrive in clusters, so this
tests circuit breakers and fallbacks better than independent random errors.

### Request Limits

Requests a provider would reject are rejected here too (`[validation]
enforce_limits = true`, the default), for models llmsim has a profile for:

| Case | OpenAI-shaped | Anthropic |
|------|---------------|-----------|
| Prompt plus output cap over the context window | 400 `context_length_exceeded` | 400 "prompt is too long: N tokens > M maximum" |
| Output cap over the model's max output | 400 `invalid_value` on the cap's param | 400 "max_tokens: N > M, ..." |
| Unknown model (`strict_models = true` only) | 404 `model_not_found` | 404 `not_found_error` |

## Prompt Caching

Repeated prompt prefixes report cached tokens the way each provider does
(`[response] prompt_caching = true`, the default). Prefixes are message,
system block and tool boundaries, so an agent loop that appends messages
keeps hitting. Entries live 5 minutes, and cached tokens skip prefill latency.

| API | When it caches | Where it shows |
|-----|----------------|----------------|
| OpenAI chat | Prompts of 1024+ tokens, automatically; 1024 + n·128 tokens | `usage.prompt_tokens_details.cached_tokens` |
| OpenAI Responses | Same | `usage.input_tokens_details.cached_tokens` |
| Anthropic Messages | Up to `cache_control` breakpoints of 1024+ tokens | `usage.cache_read_input_tokens`, `usage.cache_creation_input_tokens` (also in `message_start`) |

Anthropic's `input_tokens` excludes cached and newly cached tokens, as on the
real API.

## Thinking

- Reasoning effort scales time to first token for reasoning models
  (`reasoning_effort` / `reasoning.effort`): `none` 0.35×, `minimal` 0.5×,
  `low` 0.7×, `medium` 1×, `high` 1.8×, `xhigh` 3×, `max` 4.5×.
- Anthropic streams wait for hidden (omitted) thinking before the text starts.
- Put `[[llmsim:redacted-thinking]]` in the last user message to get a
  `redacted_thinking` block instead of `thinking`.
