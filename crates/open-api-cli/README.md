# open-api-cli

The `open-api` command-line binary: converts OpenAPI 3.x specs (JSON or YAML) into
API client collections for Postman, Bruno, Insomnia, Hoppscotch, REST
Client, Thunder Client, Yaak, Hurl, Kreya and curl, and serves the same conversion over MCP.

## Commands

```sh
open-api convert <input> [options]   # input: file path or `-` for stdin
open-api formats                     # list supported output formats
open-api mcp                         # MCP server over stdio (JSON-RPC 2.0)
open-api --version
```

## convert options

| Flag                       | Description                                          |
| -------------------------- | ---------------------------------------------------- |
| `-o`, `--out` (`--output`) | Output directory (default `./open-api-collections`)  |
| `-f`, `--format`           | Comma-separated formats or `all` (default `postman`) |
| `--name`                   | Collection name override (default `info.title`)      |
| `--base-url`               | Base URL override for all requests                   |

Output is written under `<out>/<format>/` — e.g.
`open-api-collections/postman/petstore.postman_collection.json`,
`open-api-collections/bruno/…`, `open-api-collections/rest-client/petstore.http`.

## Examples

```sh
open-api convert openapi.yaml
open-api convert openapi.yaml -f all -o ./dist
cat openapi.yaml | open-api convert - -f bruno
open-api convert petstore.yaml --name "Swagger Petstore" --base-url https://staging.example.com/v1
```

Conversion itself lives in [`open-api-core`](../open-api-core); the MCP interface in
[`open-api-mcp`](../open-api-mcp). See the crate `AGENTS.md` for conventions.
