# 05 — Data Model

- **Input:** OpenAPI 3.x document (JSON or YAML). Parsed into an internal
  spec model; `$ref`s are resolved during parse.
- **Intermediate model:** a format-neutral collection model in
  `crates/open-api-core/src/model.rs` — operations, parameters, request bodies,
  responses, auth schemes, servers. Every emitter renders this model, so a
  new client format never touches the parser.
- **Output artifacts:** per-format directory trees or archives (Postman
  collection JSON, Bruno files, Insomnia export, `.http` REST Client files,
  Hurl files, curl scripts, Kreya project, …) and self-contained HTML doc
  sites for `preview`.
- **MCP/WASM boundary:** the same intermediate model crosses the FFI —
  WASM returns serialized results; MCP returns JSON-RPC payloads.
