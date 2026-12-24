# AGENTS.md — open.api

Converts OpenAPI 3.x specifications (JSON or YAML) into ready-to-import API
client collections for Postman, Bruno, Insomnia, Hoppscotch, REST Client,
Thunder Client, Yaak, Hurl, Kreya and curl. Inspired by hand-rolled Postman
imports; see [`README.md`](./README.md).

## Layout

| Path                                    | What it is                                                                                                                                                                                                                            |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/open-api-core`                  | Conversion engine (`openapi.rs`, `model.rs`, `formats/`, `convert.rs`) **plus** the `.http` client core: `http/` parser, `{{variable}}` resolution, request preparation. Pure/offline — no transport.                                 |
| `crates/open-api-cli`                   | Thin binary: `open-api` — clap CLI over `open-api-core`.                                                                                                                                                                              |
| `crates/open-api-mcp`                   | MCP stdio server exposing the converter tools.                                                                                                                                                                                        |
| `crates/open-api-wasm`                  | `#[wasm_bindgen]` exports over `open-api-core`; also a pnpm workspace package (`@open-api/wasm`) whose generated `pkg/` is consumed by the landing app.                                                                               |
| `packages/landing`                      | Next.js + Tailwind/DaisyUI landing page **and** docs site (`/docs/*`) → GitHub Pages. See `packages/landing/AGENTS.md`.                                                                                                               |
| `packages/desktop/rune`                 | `open-api-desktop`: native Rune/rune-kit HTTP client (simple Postman-style composer) over `open-api-core` `.http` parsing and `open-api-mcp` transport; standalone crate, workspace `exclude`, own `Cargo.lock`. See its `AGENTS.md`. |
| `packages/extensions/editors/vscode`    | VS Code extension (`open-api-vscode`) over `@open-api/wasm`. See its `AGENTS.md`.                                                                                                                                                     |
| `packages/extensions/editors/zed`       | Zed extension (`open-api-zed`) embedding `open-api-core` directly; standalone crate (workspace `exclude`), built for `wasm32-wasip2`. See its `AGENTS.md`.                                                                            |
| `packages/extensions/editors/jetbrains` | JetBrains plugin (`io.github.hieudoanm.openapi.idea`) shelling out to the `open-api` CLI; standalone Gradle build (not a pnpm workspace). See its `AGENTS.md`.                                                                        |
| `scripts/`                              | `install.sh` (prebuilt release or cargo fallback) + `install-local.sh` (build from this checkout).                                                                                                                                    |
| `.github/workflows/`                    | Split CI: CLI, editor extensions, landing/Pages, release.                                                                                                                                                                             |

## Commands

```bash
cargo build --workspace          # debug build
cargo test --workspace           # all tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

JS workspace (pnpm — `packages/landing` plus the `@open-api/wasm` crate package):

```bash
pnpm install
pnpm --filter @open-api/wasm run build:wasm   # generate crates/open-api-wasm/pkg (gitignored)
pnpm dev            # landing dev server → :3000/open.api/
pnpm build          # static export → packages/landing/out
pnpm lint && pnpm typecheck && pnpm test
```

Run locally: `cargo run -p open-api-cli -- convert openapi.yaml --format all`.

## Conventions

- **Rust 2021 edition**; dependency versions are pinned with `=` in crate
  manifests — match that style when adding deps; prefer versions published
  > 7 days ago.
- Errors are explicit: `open-api-core` returns typed `ApiConvertError`s — no silent
  `unwrap()` on I/O or external input.
- `open-api-core` must not depend on clap/stdout concerns; `open-api-cli` owns argument
  parsing and I/O. Keep the dependency graph acyclic.
- New client formats: add `crates/open-api-core/src/formats/<name>.rs`, register in
  `formats/mod.rs` and `convert.rs`, extend `ClientFormat` in `model.rs`.
- Docs live in `packages/landing/docs/` as Markdown — update them when the
  CLI surface or formats change.
- Release binaries are named `cli-open-api-<target-triple>` (see `ci-cli.yaml`
  `cli-build`); `scripts/install.sh` and `RELEASE.md` depend on that naming.
- Do not commit secrets or `target/`.

## Validation

- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all`
  must be clean.
- Keep test coverage at or above 80% lines and functions for new and changed
  code — Rust: `cargo llvm-cov -p <crate> --summary-only`; landing:
  `pnpm --filter @open-api/landing run test:coverage` (vitest enforces 80% on
  statements, branches, functions and lines).
