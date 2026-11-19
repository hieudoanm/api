# 02 — Features

| Feature                    | Description                                                        |
| -------------------------- | ------------------------------------------------------------------ |
| Ten client formats         | Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder Client, Yaak, Hurl, Kreya, curl |
| `--format all`             | Emit every client collection in one invocation                     |
| `api preview`              | Standalone HTML doc sites (5 renderers) from a spec                |
| stdin input                | `-` reads the spec from stdin for pipes and editors                |
| MCP server                 | `api-mcp` exposes convert/preview tools over stdio JSON-RPC        |
| WASM package               | `@api/wasm` — same engine in the browser                           |
| Browser apps               | `/app/converter` and `/app/previewer` on the landing site          |
| Editor extensions          | VS Code (`api-vscode`), Zed (`api-zed`), JetBrains (`com.api.idea`)|
| Example regeneration       | `examples.sh` rebuilds all sample outputs from `petstore.yaml`     |
