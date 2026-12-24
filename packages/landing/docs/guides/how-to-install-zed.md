# How to install the open.api extension for Zed

The `open-api-zed` extension embeds `open-api-core` directly and adds
`/open-api` and `/open-api-formats` assistant commands for converting OpenAPI
specs.

Unlike the VS Code extension, the Zed extension is **not shipped as a prebuilt
archive** — `open-api-core` is a path dependency, so it must be built from a
full repository checkout. You need [Rust](https://rustup.rs/) installed.

## Option 1: install script (recommended)

```sh
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.api/master/scripts/install.sh | bash -- --zed
```

The script clones (or updates) the repository into `~/Downloads/open.api` and
prints the next steps. Then in Zed:

1. Open the command palette → **zed: install extension**.
2. Choose **Install Dev Extension**.
3. Select `~/Downloads/open.api/packages/extensions/editors/zed`.

## Option 2: manual checkout

```sh
git clone https://github.com/hieudoanm/open.api.git
cd open.api/packages/extensions/editors/zed
```

Then in Zed: command palette → **zed: install extension** → **Install Dev
Extension** → select that directory.

## Using it

- `/open-api <spec.yaml|json> [format]` — convert a spec to a client collection.
- `/open-api-formats` — list the supported output formats.

## Troubleshooting

- Build fails — install the Rust toolchain (`rustup`) and retry; the extension
  compiles `open-api-core` on first load.
- Dev extension missing after clone — make sure you selected
  `packages/extensions/editors/zed` (the directory containing `extension.toml`),
  not the repository root.
