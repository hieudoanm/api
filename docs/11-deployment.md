# 11 — Deployment

- **CLI:** `cargo install --path crates/api-cli`, release binaries via
  `scripts/install.sh` / GitHub Releases; `scripts/install-local.sh` builds
  from a checkout.
- **Editor extensions:** packaged per-editor under `packages/extensions/`;
  installers fetch prebuilt artifacts.
- **MCP:** run `api-mcp` from any MCP client; no service deployment needed.
- **Landing + web apps:** Next.js static export → `packages/landing/out`
  → GitHub Pages at `https://hieudoanm.github.io/api/` via CI
  (`BASE_PATH=/api`).
- **WASM:** built by `pnpm --filter @api/wasm run build:wasm`; `pkg/` is
  gitignored and regenerated in CI/dev.
