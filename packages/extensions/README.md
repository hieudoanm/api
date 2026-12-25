# packages/extensions — open.api editor extensions

Editor integrations for [open.api](../../README.md), the OpenAPI → API client
converter. All three editors expose the same two features: **convert an
OpenAPI 3.x spec** (JSON/YAML) into client collections + HTML docs, and
**run `.http` request files**.

## Layout

- `editors/vscode/` (`open-api-vscode`) — VS Code extension: spec conversion
  command and `.http` request runner, powered by the same `@open-api/wasm`
  build used by the CLI, landing converter, and browser tools.
- `editors/zed/` (`open-api-zed`) — Zed extension: Rust `cdylib`
  (`wasm32-wasip2`) embedding `open-api-core` directly — conversion runs
  in-process as assistant slash commands (no CLI subprocess).
- `editors/jetbrains/` (`open-api-jetbrains`) — IntelliJ Platform plugin
  (Kotlin) shelling out to the `open-api` CLI.

## Commands

Run inside each editor directory:

```bash
pnpm install && pnpm build && pnpm typecheck && pnpm lint   # vscode
cargo build --target wasm32-wasip2                          # zed
./gradlew build                                             # jetbrains
```

## Conventions

- Output layout is fixed: `open-api-collections/<format>/…` next to the spec;
  keep format lists (`formats()` + `all`) consistent across editors.
- Zed's `extension.toml` `[slash_commands.*]` entries must match the `match`
  arms in `src/lib.rs`; keep `Cargo.lock` committed (Zed builds from source).
- JetBrains argument building lives in pure, IDE-free helpers
  (`OpenApiCli.kt`) — keep `ProcessBuilder` work off the EDT.
