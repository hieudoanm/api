# AGENTS.md — open-api-cli

Thin `open-api` binary over `open-api-core` + `open-api-mcp`. See the root
[`AGENTS.md`](../../AGENTS.md).

## Layout

- `src/main.rs` — clap derive CLI. Subcommands: `convert`, `preview`,
  `formats`, `run`, `mcp`.

## Commands

```bash
cargo run -p open-api-cli -- --help
cargo test --workspace
cargo llvm-cov -p open-api-cli   # coverage gate
```

## Conventions

- `convert <input>` — input is a file path or `-` for stdin (no URL fetching).
  `-o/--out` (alias `--output`, default `./open-api-collections`), `-f/--format`
  comma-separated or `all` (default `postman`), `--name`, `--base-url`.
  Client formats only: postman, bruno, insomnia, hoppscotch, rest-client,
  thunder-client, yaak, hurl, kreya, curl.
- `preview <input>` — same input/output/name flags (`--out` default
  `./open-api-docs`, default format `swagger-ui`). Preview formats only:
  swagger-ui, redoc, scalar, stoplight, rapidoc.
- Output layout: files land in `<out>/<format>/…` (`format.as_str()` dir).
- Diagnostics (`wrote …`) go to stderr; clap owns usage errors (exit 2) and
  help/version; runtime errors exit 1 via anyhow.
- `run <file.http>` — executes `.http` requests via `open_api_mcp::http_exec`
  (ureq). Flags: `-r/--request` name-or-index selector, `-v/--var KEY=VALUE`
  (repeatable, highest precedence), `--env-file`, `--json`. Variable
  precedence: env-file < file `@vars` < `--var`. Unresolved `{{vars}}` warn
  on stderr; transport errors are reported per request and exit 1 after all
  requests ran. Non-2xx statuses are not errors.
- `open-api mcp` runs the stdio MCP server from `open-api-mcp` — the CLI owns no MCP
  logic itself.
- Keep it thin: argument parsing + file/stdin I/O only; all conversion lives
  in `open-api-core`, all protocol handling in `open-api-mcp`.

## Validation

- `cargo test --workspace` and coverage at or above 80% lines and functions
  (`cargo llvm-cov -p open-api-cli`).
