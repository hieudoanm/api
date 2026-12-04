# 04 — Architecture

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

---

## Pipeline

```
OpenAPI spec (JSON/YAML, file | stdin)
        │
        ▼
api-core parser ──► spec model ──► $ref resolution
        │
        ▼
intermediate collection model  (model.rs — format-neutral)
        │
        ├──► emitters: formats/{postman,bruno,insomnia,hoppscotch,
        │    rest-client,thunder-client,yaak,hurl,kreya,curl}.rs
        ├──► preview emitters: swagger-ui, redoc, scalar, stoplight, rapidoc
        │
        ▼
api-cli (FS/stdin → --out)   api-mcp (JSON-RPC stdio)   api-wasm (@api/wasm)
```

## Crate boundaries

| Crate      | Responsibility                    | Depends on |
| ---------- | --------------------------------- | ---------- |
| `api-core` | Parse, model, all emitters        | —          |
| `api-cli`  | Args, IO, exit codes              | api-core   |
| `api-mcp`  | MCP JSON-RPC tool surface         | api-core   |
| `api-wasm` | wasm-bindgen facade → `@api/wasm` | api-core   |

Dependency rule: nothing outside `api-core` knows about OpenAPI or the
collection model; surfaces only marshal inputs/outputs.

## Key decisions

- **Format-neutral IR:** adding a client format = one `formats/<name>.rs`
  - registration in `formats/mod.rs` and `convert.rs` + `ClientFormat`
    variant in `model.rs`.
- **Single engine, many surfaces:** CLI, MCP, WASM and editor extensions
  share `api-core`, so behaviour cannot drift between them.
- **Static-first web:** the landing site is a static export; the converter
  apps run WASM client-side — no server component, no uploads.

## Data flow notes

- stdin (`-`) streams the spec through the same parser as file input.
- `--format all` runs each emitter independently over the same parsed
  model — emitters must not mutate shared state.
- WASM boundary serializes the intermediate result; keep payloads
  JSON-shaped for cheap marshalling.
