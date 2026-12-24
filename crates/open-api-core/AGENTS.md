# AGENTS.md — open-api-core

Conversion engine for open.api. See the root [`AGENTS.md`](../../AGENTS.md).

## Layout

- `src/openapi.rs` — OpenAPI 3.x parser (JSON or YAML via `serde_json` /
  `serde_yml` fallback): info, servers (variables resolved), paths →
  operations, parameters, request bodies (JSON/form/multipart/text),
  security schemes → `ApiAuth`.
- `src/model.rs` — wire types: `ApiCollection`/`ApiFolder`/`ApiRequest`,
  `ApiParameter`, `ApiBody`, `ApiAuth`, `ClientFormat` (+ `ALL`, `CLIENTS`,
  `PREVIEWS`, `parse`, `as_str`, file-name helpers), `ConvertOptions`,
  `ConversionFile`, `ApiConvertError` (via `thiserror`).
- `src/convert.rs` — `convert_collection` / `convert_openapi` /
  `convert_openapi_all` dispatching on `ClientFormat`.
- `src/formats/` — client emitters: `postman.rs`, `bruno.rs`, `insomnia.rs`,
  `hoppscotch.rs`, `rest_client.rs`, `thunder_client.rs`, `yaak.rs`,
  `hurl.rs`, `kreya.rs`, `curl.rs`; preview emitters (standalone HTML docs
  pages embedding the raw spec via `ApiCollection::spec`): `swagger_ui.rs`,
  `redoc.rs`, `scalar.rs`, `stoplight.rs`, `rapidoc.rs`; shared helpers in
  `util.rs` (`unique_slug`, `auth_for_request`, media-type helpers).
- `src/http/` — `.http` request-file support (REST Client / JetBrains Http
  Client grammar): `parser.rs` (`###` separators, request line, headers,
  body, `@file` vars), `variables.rs` (`{{var}}` substitution with
  unresolved-name reporting, `parse_env` for KEY=VALUE files, `select` by
  name/index), `mod.rs` wire types (`HttpFile`, `HttpRequest`,
  `PreparedRequest`, `HttpError`, `merge_variables`). Transport-agnostic —
  execution lives in `open-api-mcp::http_exec` (ureq).

## Commands

```bash
cargo test -p open-api-core
cargo llvm-cov -p open-api-core --summary-only
```

## Conventions

- Pure library: no clap, no stdin/stdout, no file I/O, no network — callers
  get `Result<Vec<ConversionFile>>` / `HttpResult<T>` and decide what to do
  with the bytes. HTTP execution is deliberately _not_ here; it lives in
  `open-api-mcp::http_exec` so `open-api-core` stays offline-testable.
- Adding a client format: new `formats/<name>.rs`, register in
  `formats/mod.rs`, add the `ClientFormat` variant + match arm in
  `convert.rs`, extend `parse`/`as_str`/`ALL`/`CLIENTS`/file-name helpers in
  `model.rs`. Preview (docs-UI) formats use `PREVIEWS` instead and emit HTML.

## Validation

- `cargo test -p open-api-core`; keep coverage at or above 80% lines and functions
  — verify with `cargo llvm-cov -p open-api-core --summary-only`.
