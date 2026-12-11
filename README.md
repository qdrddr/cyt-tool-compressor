# cyt-tool-compressor

Standalone SDK to compress MCP tool payloads on LLM API requests (Anthropic Messages, OpenAI Chat Completions, OpenAI Responses). Unlike message-only compressors, this library **stubs or replaces `tools[]`** and appends selected definitions to the **last user turn** as `<agent-tools>` (default).

## Rust

```bash
cargo build -p cyt-tool-compressor --features cli
```

```rust
use cyt_tool_compressor::{transform, Protocol};
use cyt_tool_compressor::TransformOptions;
use serde_json::json;

let body = json!({ /* request */ });
let result = transform(Protocol::AnthropicMessage, &body, &TransformOptions::default())?;
```

## CLI

```bash
echo '{"messages":[{"role":"user","content":"hello"}],"tools":[...]}' \
  | cyt-tool-compressor transform --protocol anthropic/message
```

Protocols: `anthropic/message`, `openai/completions`, `openai/responses`.

## C FFI

Build with `--features ffi`. See `cyt-tool-compressor/cyt_tool_compressor.h` and `sdk/c/`.

```c
int cyt_tc_transform(const char *protocol, const char *request_json,
                     const char *options_json, char **out_body, char **out_report);
```

Free outputs with `cyt_tc_free_string`.

## Python (maturin)

```bash
cd sdk/python && maturin develop --features python
```

```python
from cyt_tool_compressor import transform
body, report = transform("anthropic/message", {"messages": [...], "tools": [...]})
```

## Go

See `sdk/go/` — CGO wrapper around `cyt_tc_transform`.

## TypeScript (NAPI)

```bash
cd sdk/typescript && npm install && npm run build
```

Requires `cargo build -p cyt-tool-compressor --features node` (or `npm run build:native`).

## Contrast with LiteLLM Headroom

[Headroom](https://docs.litellm.ai/docs/proxy/headroom) compresses **messages only**. cyt-tool-compressor **stubs `tools[]`** and injects selected MCP definitions into the **last user turn** as `<agent-tools>`.

## License

Apache-2.0 — see [LICENSE](LICENSE) and [NOTICE](NOTICE).
