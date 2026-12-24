# CLI reference

```text
open-api convert <spec> [options]
open-api preview <spec> [options]
open-api run <file.http> [options]
```

`convert` emits API client collections; `preview` emits standalone HTML
documentation pages. Each command only accepts formats from its own group —
`convert` rejects preview formats and vice versa. `run` executes requests from a
`.http` file (the REST Client / JetBrains Http Client format).

## `open-api run`

Executes every request in a `.http` file — or a single one selected by
`-r`/`--request` (request name or 1-based index; default: all).

`.http` grammar: `###` starts a named request, `METHOD url` (method optional,
defaults to `GET`) is the request line, `Key: Value` lines are headers, the
first blank line starts the body, and `@name = value` lines define file
variables. `{{name}}` placeholders are resolved in URLs, headers and bodies.

Variable precedence (lowest to highest): `--env-file` KEY=VALUE pairs → file
`@vars` → `-v`/`--var KEY=VALUE`.

| Flag                | Description                                           |
| ------------------- | ----------------------------------------------------- |
| `-r`, `--request`   | Request name or 1-based index (default: all requests) |
| `-v`, `--var`       | Extra variable `KEY=VALUE` (repeatable)               |
| `--env-file <path>` | Load variables from a KEY=VALUE file                  |
| `--json`            | Emit machine-readable JSON instead of text            |

Unresolved `{{variables}}` are left literal and reported as warnings on stderr.
Non-2xx responses are printed like any other response; transport failures (DNS,
TLS, timeout) are reported per request and make the command exit `1` after all
requests have run.

```sh
# Run every request in a file
open-api run ./requests.http

# Run one request, overriding a variable
open-api run ./requests.http -r "Create user" -v host=staging.api.dev

# Load shared secrets from an env file, JSON output for scripting
open-api run ./requests.http --env-file .env --json
```

## Arguments

| Argument | Description                                                      |
| -------- | ---------------------------------------------------------------- |
| `<spec>` | Path to an OpenAPI 3.x document (JSON or YAML), or `-` for stdin |

## Options

| Flag               | Description                                                                                                                                                                                                                                              |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `-f`, `--format`   | `convert`: `postman`, `bruno`, `insomnia`, `hoppscotch`, `rest-client`, `thunder-client`, `yaak`, `hurl`, `kreya`, `curl`, `all` (default: `postman`). `preview`: `swagger-ui`, `redoc`, `scalar`, `stoplight`, `rapidoc`, `all` (default: `swagger-ui`) |
| `-o`, `--out`      | Output directory (`convert` default: `./open-api-collections`; `preview` default: `./open-api-docs`); `--output` is also accepted                                                                                                                        |
| `--name <name>`    | Collection name override (default: `info.title`)                                                                                                                                                                                                         |
| `--base-url <url>` | `convert` only — override the server URL for all requests                                                                                                                                                                                                |

## Global flags

| Flag              | Description   |
| ----------------- | ------------- |
| `-h`, `--help`    | Print help    |
| `-V`, `--version` | Print version |

`open-api formats` lists every supported format name (client and preview).

## Exit codes

| Code | Meaning                                            |
| ---- | -------------------------------------------------- |
| `0`  | Conversion succeeded                               |
| `1`  | Spec/file could not be parsed, or a request failed |
| `2`  | CLI usage error                                    |

## Examples

```sh
# Convert a local YAML spec to a Postman collection
open-api convert ./openapi.yaml

# Emit all client formats into ./dist
open-api convert ./openapi.json --format all --out ./dist

# Convert from stdin
cat openapi.yaml | open-api convert - --format bruno --out ./dist

# Bruno collection named after the API, pointed at staging
open-api convert openapi.yaml --format bruno --name acme --base-url https://staging.acme.dev/v1

# Generate browsable API docs (Swagger UI, ReDoc, Scalar, Stoplight, RapiDoc)
open-api preview openapi.yaml --format all --out ./docs
```
