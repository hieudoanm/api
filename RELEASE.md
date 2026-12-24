# open.api — latest build

![open.api — OpenAPI to API client collections](assets/branding/png/og.png)

open.api converts OpenAPI 3.x specs (JSON or YAML) into ready-to-import collections
for Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya and curl — or into
standalone browsable API docs pages (Swagger UI, ReDoc, Scalar, Stoplight
Elements, RapiDoc) via `open-api preview`. One Rust CLI, no
cloud, no accounts.

### Download

| Platform            | Asset                                      |
| ------------------- | ------------------------------------------ |
| Linux x86_64        | `cli-open-api-x86_64-unknown-linux-gnu`    |
| Linux ARM64         | `cli-open-api-aarch64-unknown-linux-gnu`   |
| macOS Apple Silicon | `cli-open-api-aarch64-apple-darwin`        |
| macOS Intel         | `cli-open-api-x86_64-apple-darwin`         |
| Windows x86_64      | `cli-open-api-x86_64-pc-windows-msvc.exe`  |
| Windows ARM64       | `cli-open-api-aarch64-pc-windows-msvc.exe` |
| VS Code extension   | `extension-vscode-open-api.vsix`           |
| Zed extension       | `extension-zed-open-api.tar.gz`            |
| JetBrains plugin    | `extension-jetbrains-open-api.zip`         |

Or install from source:

```sh
./scripts/install.sh --cli        # release binary
./scripts/install.sh --vscode     # VS Code extension (.vsix)
./scripts/install.sh --zed        # Zed extension (repo checkout)
./scripts/install.sh --jetbrains  # JetBrains plugin (.zip)
./scripts/install-local.sh        # build everything from this checkout
cargo install open-api-cli           # once published
```

### Quick start

```sh
open-api convert openapi.yaml --format all --out ./collections
open-api preview openapi.yaml --format all --out ./docs
```

### Documentation

- [README](https://github.com/hieudoanm/open.api#readme)
- [Docs site](https://hieudoanm.github.io/open.api/docs/)
