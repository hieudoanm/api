# 10 — Implementation Plan

Delivered phases (all complete):

1. **Core engine** — OpenAPI parser + intermediate model + first emitters.
2. **Client formats** — all ten formats registered in `formats/mod.rs`.
3. **CLI** — `convert`/`preview` commands, stdin/stdout, `examples.sh`.
4. **Surfaces** — `open-api-mcp` stdio server, `open-api-wasm` + `@open-api/wasm`.
5. **Web** — landing site + `/app/converter` + `/app/previewer`.
6. **Editor extensions** — VS Code, Zed, JetBrains.

Future candidates: additional OpenAPI versions, more client formats,
collection diff/merge utilities.
