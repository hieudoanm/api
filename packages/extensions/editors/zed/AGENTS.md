# AGENTS.md — `packages/extensions/editors/zed`

Zed extension for open.api: a Rust crate compiled to `wasm32-wasip2` that embeds
`open-api-core` (path dependency) and exposes assistant slash commands —
OpenAPI→collection conversion plus `.http` request execution. Unlike
`vectors-zed` there is no CLI subprocess — conversion runs in-process.

## Layout

| Path             | Holds                                                                                             |
| ---------------- | ------------------------------------------------------------------------------------------------- |
| `extension.toml` | Zed manifest: id, metadata, `[slash_commands.*]` (`open-api`, `open-api-formats`, `open-api-run`) |
| `Cargo.toml`     | cdylib crate; deps `zed_extension_api` + `open-api-core` (path)                                   |
| `src/lib.rs`     | `Extension` impl: `run_slash_command` → `open_api_core` convert → text                            |
| `Makefile`       | `build` / `package` / `lint` / `format` / `clean`                                                 |
| `download/`      | `extension-zed-open-api.tar.gz` release artifact (gitignored)                                     |

## Commands

```bash
make build      # wasm32-wasip2 debug build
make package    # → download/extension-zed-open-api.tar.gz
make lint       # clippy
make format     # rustfmt
```

## Conventions

- Build target is **`wasm32-wasip2`** (not `wasip1`, not
  `wasm32-unknown-unknown`). `make build`/`make package` handle it.
- Keep `Cargo.lock` committed — Zed builds from source and the lockfile keeps
  `zed_extension_api`/`open-api-core` deps reproducible.
- `open-api-core` is a **path dependency** (`../../../crates/open-api-core`), so the
  extension only builds inside this monorepo checkout. If it is ever
  submoduled into zed-industries/extensions, `open-api-core` must be published or
  vendored first.
- Zed's extension API cannot write into the worktree — converted files are
  returned as slash-command text (fenced code blocks). Do not invent a write
  surface; if upstream adds one (or an MCP/context-server surface), migrate.
- `/open-api-run` executes `.http` files through `zed_extension_api::http_client`
  (real HTTP, but the API exposes no status code — output is headers + body).
  Variables come only from `@file` vars; methods outside get/head/post/put/
  delete/options/patch are reported as errors.
- `ClientFormat::ALL` includes client **and** preview formats; `/open-api` accepts
  any of them plus `all` (via `convert_openapi_all`).
- Release asset name is fixed: `extension-zed-open-api.tar.gz`.

## Validation

- `make lint` (clippy) and `make build` for `wasm32-wasip2` must pass.
