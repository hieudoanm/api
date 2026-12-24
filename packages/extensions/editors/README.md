# open.api — editor extensions

Editor integrations for [open.api](https://github.com/hieudoanm/open.api) — convert
OpenAPI 3.x specs (JSON/YAML) into ready-to-import API client collections
(Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak,
Hurl, Kreya, curl) plus HTML docs previews, powered by `open-api-core` / `@open-api/wasm`.

| Editor    | Directory    | Stack                  | How it works                                                                 |
| --------- | ------------ | ---------------------- | ---------------------------------------------------------------------------- |
| VS Code   | `vscode/`    | TypeScript             | Runs the `@open-api/wasm` build in-process (`open-api-vscode`)               |
| Zed       | `zed/`       | Rust → `wasm32-wasip2` | Embeds `open-api-core` directly (`open-api-zed`)                             |
| JetBrains | `jetbrains/` | Kotlin + Gradle        | `io.github.hieudoanm.openapi.idea` plugin shelling out to the `open-api` CLI |

## Build

```bash
# VS Code — vsix via vsce
pnpm --filter open-api-vscode build
pnpm --filter open-api-vscode package        # → build/extension-vscode-open-api.vsix

# Zed — wasm extension (no xcodegen needed)
make -C packages/extensions/editors/zed package

# JetBrains — plugin zip via the IntelliJ Gradle plugin
cd packages/extensions/editors/jetbrains && ./gradlew buildPlugin
```

Per-extension READMEs and `AGENTS.md` files document commands, packaging, and
conventions in detail.
