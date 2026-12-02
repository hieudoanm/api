# 04 — Architecture

See [`architecture.md`](architecture.md) for the detailed engineering notes.

- **`crates/api-core`** owns everything: OpenAPI parsing, `$ref` handling,
  the intermediate collection model (`model.rs`), and every emitter under
  `formats/` (`convert.rs` registers them).
- **`crates/api-cli`** is a thin binary over `api-core`: argument parsing,
  file/stdin input, `--out` layout, exit codes.
- **`crates/api-mcp`** exposes `api-core` as MCP tools over newline-delimited
  JSON-RPC 2.0 on stdio.
- **`crates/api-wasm`** wraps `api-core` for `wasm32`; `pnpm --filter
  @api/wasm run build:wasm` emits `pkg/` consumed by `packages/landing` as
  `@api/wasm`.
- **Editor extensions** (`packages/extensions/{vscode,zed,jetbrains}`) drive
  the CLI or the WASM package; none reimplement conversion.
- **`packages/landing`** is a Next.js static export (`output: "export"`,
  `basePath: /api`) hosting marketing pages, docs, and the two web apps.
