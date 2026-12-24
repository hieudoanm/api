# 01 — Requirements

## Functional requirements

- **FR-1** Parse OpenAPI 3.x JSON and YAML documents, including `$ref`
  resolution sufficient for real-world specs.
- **FR-2** Emit collections for Postman, Bruno, Insomnia, Hoppscotch,
  REST Client, Thunder Client, Yaak, Hurl, Kreya and curl (`--format all`
  emits every format in one run).
- **FR-3** Emit standalone browsable doc sites: Swagger UI, ReDoc, Scalar,
  Stoplight Elements, RapiDoc (`open-api preview`).
- **FR-4** Accept input from a file path or `-` (stdin); write to `--out`
  or stdout-friendly layouts.
- **FR-5** Expose the same conversion engine over MCP (stdio JSON-RPC) and
  WASM so editor extensions and browser apps share one implementation.
- **FR-6** Provide batch regeneration (`examples.sh`) so committed example
  outputs stay in sync with `petstore.yaml`.

## Non-functional requirements

- **NFR-1** Single Rust core (`open-api-core`) — CLI, MCP, WASM and extensions
  must not fork conversion logic.
- **NFR-2** Offline operation: no network access at conversion time.
- **NFR-3** Deterministic output: same spec + same version → same bytes.
- **NFR-4** Reasonable performance on specs up to a few thousand operations.
