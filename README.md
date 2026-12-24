# open.api

[![CI](https://github.com/hieudoanm/open.api/actions/workflows/ci-cli.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/open.api/actions/workflows/ci-cli.yaml?branch=master) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

OpenAPI to API client collections and docs — a Rust CLI that converts OpenAPI
3.x specs (JSON or YAML) into ready-to-import collections for Postman, Bruno,
Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya and curl,
or into standalone browsable API documentation pages (Swagger UI, ReDoc,
Scalar, Stoplight Elements, RapiDoc).

![open.api — OpenAPI to API client collections](assets/branding/png/og.png)

**Live demo:** <https://hieudoanm.github.io/open.api/app/>

![open.api demo](assets/demo/png/terminal.png)

Topics: `openapi`, `rust`, `cli`, `postman`, `api-clients`, `wasm`, `mcp`

## Table of Contents

- [open.api](#openapi)
  - [Table of Contents](#table-of-contents)
  - [Features](#features)
  - [Get Started](#get-started)
    - [Install the CLI](#install-the-cli)
    - [Quick start](#quick-start)
  - [Repository layout](#repository-layout)
  - [Commands](#commands)
  - [Contributing](#contributing)
  - [License](#license)

## Features

- **Ten client formats** — Postman, Bruno, Insomnia, Hoppscotch, REST Client,
  Thunder Client, Yaak, Hurl, Kreya and curl, or `all` in one run.
- **Browsable docs** — `open-api preview` emits standalone HTML doc sites (Swagger
  UI, ReDoc, Scalar, Stoplight Elements, RapiDoc).
- **Editor extensions** — VS Code, Zed and JetBrains plugins drive the same
  converter through `@open-api/wasm` / the CLI.
- **MCP server** — `open-api-mcp` exposes the converter tools over stdio JSON-RPC
  for LLM clients.
- **No-install web apps** — `/app/converter` and `/app/previewer` on the
  landing page run the WASM build entirely in the browser.
- **Batch friendly** — reads files or stdin (`-`); `examples/examples.sh` regenerates
  every format from `petstore.yaml`.

## Get Started

### Install the CLI

```bash
./scripts/install.sh [--cli|--vscode|--zed|--jetbrains]   # prebuilt release
./scripts/install-local.sh [--cli|--vscode|--zed|--jetbrains]
```

Or from source:

```bash
cargo install --path crates/open-api-cli
```

Editor extensions live in `packages/extensions/`: `vscode` (`open-api-vscode`,
WASM in-editor), `zed` (`open-api-zed`, embeds `open-api-core`), and `jetbrains`
(`io.github.hieudoanm.openapi.idea`, shells out to the `open-api` CLI).

### Quick start

```bash
cargo run -p open-api-cli -- convert examples/petstore.yaml --format all --out ./collections
# or, after installing the binary:
open-api convert openapi.yaml --format postman --out ./collections
# or generate browsable API docs (HTML):
open-api preview openapi.yaml --format all --out ./docs
```

`open-api convert` supports `postman`, `bruno`, `insomnia`, `hoppscotch`,
`rest-client`, `thunder-client`, `yaak`, `hurl`, `kreya`, `curl` — or `all`.
`open-api preview` supports `swagger-ui`, `redoc`, `scalar`, `stoplight`, `rapidoc`
— or `all`. Inputs are OpenAPI 3.x JSON/YAML files, or `-` for
stdin. No-install browser apps live on the landing page: `/app/converter` and
`/app/previewer` under <https://hieudoanm.github.io/open.api/app/>.
See `packages/landing/docs/` for the full CLI reference.

## Repository layout

| Path                           | What it is                                                                                         |
| ------------------------------ | -------------------------------------------------------------------------------------------------- |
| `crates/open-api-core`         | Conversion engine: OpenAPI parsing, intermediate collection model, emitters.                       |
| `crates/open-api-cli`          | The `open-api` command-line binary on top of `open-api-core`.                                      |
| `crates/open-api-mcp`          | MCP stdio server exposing the converter tools.                                                     |
| `crates/open-api-wasm`         | WebAssembly bindings over `open-api-core`, consumed by the landing app as `@open-api/wasm`.        |
| `packages/landing`             | Next.js static-export landing page + docs site → GitHub Pages at `/open.api`.                      |
| `packages/desktop/rune`        | `open-api-desktop`: native Rune/rune-kit HTTP client over the shared `.http` parser and transport. |
| `packages/extensions/editors/` | VS Code (`@open-api/wasm`), Zed (wasm32-wasip2 over `open-api-core`), JetBrains (CLI shell-out).   |
| `assets/`                      | Canonical branding/demo SVGs; PNGs are generated (`svg-to-png.sh`, `sync-assets.sh`).              |
| `examples/`                    | `petstore.yaml` sample spec + `examples/examples.sh` batch conversion (clients + doc previews).    |
| `scripts/`                     | `install.sh` / `install-local.sh` installers.                                                      |

## Commands

```bash
cargo build --workspace          # debug build
cargo test --workspace           # Rust tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all

pnpm install                     # JS workspace (packages/landing + @open-api/wasm)
pnpm --filter @open-api/wasm run build:wasm  # generate crates/open-api-wasm/pkg (gitignored)
pnpm dev                         # landing dev server → :3000/open.api/
pnpm build                       # landing static export → packages/landing/out
pnpm lint && pnpm typecheck && pnpm test
```

See `packages/landing/AGENTS.md` and `packages/landing/docs/` for the site and
documentation conventions.

## Contributing

New client formats: add `crates/open-api-core/src/formats/<name>.rs`, register it
in `formats/mod.rs` and `convert.rs`, and extend `ClientFormat` in `model.rs`.
Docs live in `packages/landing/docs/` — update them when the CLI surface or
formats change. Please read [`CONTRIBUTING.md`](CONTRIBUTING.md) and
[`AGENTS.md`](AGENTS.md) first.

## License

[MIT](LICENSE)
