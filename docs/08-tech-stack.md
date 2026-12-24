# 08 — Tech Stack

| Layer       | Technology                                                      |
| ----------- | --------------------------------------------------------------- |
| Language    | Rust (2024-era toolchain, workspace `crates/*`)                 |
| CLI         | `open-api-cli` on `open-api-core`; MCP via JSON-RPC stdio       |
| WASM        | `open-api-wasm` (`wasm32`) → `@open-api/wasm` via wasm-pack     |
| Web         | Next.js 16 static export, React, TypeScript, Tailwind + DaisyUI |
| Extensions  | VS Code/Zed extensions (WASM), JetBrains plugin (CLI)           |
| Tests       | `cargo test`, Vitest (landing)                                  |
| CI/Deploy   | GitHub Actions; landing → GitHub Pages at `/open.api`           |
| Package mgr | cargo + pnpm workspaces + Turborepo                             |
