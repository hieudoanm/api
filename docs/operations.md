# Operations — api

## Build & release

```bash
cargo build --release --workspace
cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
```

Release artifacts: platform binaries attached to GitHub Releases;
`install.sh` resolves `latest` (or a tag) and verifies checksums where
provided.

## Regenerating assets

- `assets/svg-to-png.sh` — SVG → PNG for branding/demo.
- `assets/sync-assets.sh` — sync canonical SVGs into `packages/landing/public`.
- `pnpm --filter @api/wasm run build:wasm` — rebuild `crates/api-wasm/pkg`.
- `examples/examples.sh` — regenerate all sample collections/docs.

## Deployment

- Landing + web apps: CI builds `packages/landing` with `BASE_PATH=/api`
  and deploys `out/` to GitHub Pages.
- WASM pkg is a build artifact — CI rebuilds it; do not commit `pkg/`.

## Health & debugging

- Converter is offline and deterministic — bugs reproduce from the spec
  file alone; keep the failing spec as a fixture.
- MCP issues: test with `api-mcp` directly over stdio before debugging
  clients.
- Landing issues: `pnpm --filter @api/landing dev` serves at `/api/`.

## Security

- No telemetry or network egress in `api-core`.
- Editor extensions execute only local conversion (WASM or CLI subprocess).
