# 08 — Tech Stack

| Layer         | Technology                                             |
| ------------- | ------------------------------------------------------ |
| Language      | Rust (2024-era toolchain, workspace `crates/*`)        |
| CLI           | `api-cli` on `api-core`; MCP via JSON-RPC stdio        |
| WASM          | `api-wasm` (`wasm32`) → `@api/wasm` via wasm-pack      |
| Web           | Next.js 16 static export, React, TypeScript, Tailwind + DaisyUI |
| Extensions    | VS Code/Zed extensions (WASM), JetBrains plugin (CLI)  |
| Tests         | `cargo test`, Vitest (landing)                         |
| CI/Deploy     | GitHub Actions; landing → GitHub Pages at `/api`       |
| Package mgr   | cargo + pnpm workspaces + Turborepo                    |
