# 06 — API Specification

`open-api` is a CLI; its contract is the command surface.

## `open-api convert <spec>`

| Flag       | Values                                                                                                      |
| ---------- | ----------------------------------------------------------------------------------------------------------- |
| `--format` | `postman` `bruno` `insomnia` `hoppscotch` `rest-client` `thunder-client` `yaak` `hurl` `kreya` `curl` `all` |
| `--out`    | Output directory                                                                                            |
| input      | File path or `-` for stdin                                                                                  |

## `open-api preview <spec>`

| Flag       | Values                                                    |
| ---------- | --------------------------------------------------------- |
| `--format` | `swagger-ui` `redoc` `scalar` `stoplight` `rapidoc` `all` |
| `--out`    | Output directory                                          |

## MCP surface (`open-api-mcp`)

Newline-delimited JSON-RPC 2.0 over stdio: `initialize`, `tools/list`,
`tools/call` for the conversion/preview operations.

## Errors

Invalid specs, unknown formats, and I/O failures exit non-zero with a
message on stderr; parse errors identify the failing spec location.
