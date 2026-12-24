# 11 — Deployment

- **CLI:** `cargo install --path crates/open-api-cli`, release binaries via
  `scripts/install.sh` / GitHub Releases; `scripts/install-local.sh` builds
  from a checkout.
- **Editor extensions:** packaged per-editor under `packages/extensions/`;
  installers fetch prebuilt artifacts.
- **MCP:** run `open-api-mcp` from any MCP client; no service deployment needed.
- **Landing + web apps:** Next.js static export → `packages/landing/out`
  → GitHub Pages at `https://hieudoanm.github.io/open.api/` via CI
  (`BASE_PATH=/open.api`).
- **WASM:** built by `pnpm --filter @open-api/wasm run build:wasm`; `pkg/` is
  gitignored and regenerated in CI/dev.
