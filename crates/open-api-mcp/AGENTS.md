# AGENTS.md — open-api-mcp

MCP (Model Context Protocol) server exposing open.api's OpenAPI→collection
conversion as tools over stdio. Part of the `open-api-*` workspace.

## Layout

- `src/lib.rs` — stdio JSON-RPC loop (`serve()`); protocol handling in
  `handle_message`/`call_tool`.
- `src/http_exec.rs` — ureq transport for `.http` requests: `execute` takes
  an `open_api_core::PreparedRequest` and returns `HttpResponse` (status,
  headers, body, elapsed). Non-2xx is `Ok`; only transport failures are
  `Err`. Shared by `open-api run` and the `http_run` tool.

## Commands

```bash
cd crates
cargo test -p open-api-mcp
cargo llvm-cov -p open-api-mcp --summary-only   # lines+functions >= 80%
cargo clippy -p open-api-mcp
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | ./target/debug/open-api mcp
```

## Conventions

- Newline-delimited JSON-RPC 2.0, protocol `2024-11-05` — matches what MCP
  clients expect: `initialize` → `notifications/initialized` → `tools/list` →
  `tools/call`.
- Core logic lives in `handle_message`/`call_tool` (pure, testable); `serve()`
  is only the stdio loop — nothing but frames on stdout.
- External deps: `serde_json` (protocol) and `ureq` (HTTP transport for
  `http_exec`). All real work goes through `open-api-core` (`parse_openapi`,
  `convert_openapi`, `ClientFormat`, `parse_http`, `prepare_http`,
  `select_http`) — no duplicated logic.
- Tool names: `list_formats`, `openapi_info`, `convert_openapi`,
  `http_parse`, `http_prepare`, `http_run` — keep them stable; MCP clients
  cache schemas. The `http_*` tools take `source` or `path` (a `.http`
  file), optional `request` selector, `vars` (JSON object, highest
  precedence), and `env_file` (KEY=VALUE). Variable precedence:
  env_file < file `@vars` < `vars`.
- `convert_openapi` returns generated files as `{format, path, content}`
  JSON — it never writes to disk; the caller decides where output lands.
- Spec input is `source` (inline text) or `path` (file on disk) — there is no
  URL fetching, matching the CLI.

## Validation

- `cargo test -p open-api-mcp` + the manual JSON-RPC smoke command above.
