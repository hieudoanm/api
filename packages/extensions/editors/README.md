# api — editor extensions

Editor integrations for [api](https://github.com/hieudoanm/api) — convert
OpenAPI 3.x specs (JSON/YAML) into ready-to-import API client collections
(Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak,
Hurl, Kreya, curl) plus HTML docs previews, powered by `api-core` / `@api/wasm`.

| Editor    | Directory    | Stack                  | How it works                                         |
| --------- | ------------ | ---------------------- | ---------------------------------------------------- |
| VS Code   | `vscode/`    | TypeScript             | Runs the `@api/wasm` build in-process (`api-vscode`) |
| Zed       | `zed/`       | Rust → `wasm32-wasip2` | Embeds `api-core` directly (`api-zed`)               |
| JetBrains | `jetbrains/` | Kotlin + Gradle        | `com.api.idea` plugin shelling out to the `api` CLI  |

## Build

```bash
# VS Code — vsix via vsce
pnpm --filter api-vscode build
pnpm --filter api-vscode package        # → build/extension-vscode-api.vsix

# Zed — wasm extension (no xcodegen needed)
make -C packages/extensions/editors/zed package

# JetBrains — plugin zip via the IntelliJ Gradle plugin
cd packages/extensions/editors/jetbrains && ./gradlew buildPlugin
```

Per-extension READMEs and `AGENTS.md` files document commands, packaging, and
conventions in detail.
