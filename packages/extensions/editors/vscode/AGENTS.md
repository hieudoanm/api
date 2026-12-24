# AGENTS.md — packages/extensions/editors/vscode

VS Code extension: **open.api: Convert OpenAPI Spec** + **open.api: Run .http
Request**. Converts OpenAPI 3.x JSON/YAML specs to API client collections and
HTML docs previews, and executes `.http` request files, with the same
`@open-api/wasm` build used by the CLI, landing converter, and browser tools.

## Layout

- `src/extension.ts` — spec conversion command: spec pick (active editor or open
  dialog), format quick pick (`formats()` + `all`), wasm convert, write
  `open-api-collections/<format>/…` next to the spec
- `src/http.ts` — `.http` runner: file pick (active `.http`/`.rest` editor or
  dialog), request quick pick via `http_parse`, variable merge via
  `http_prepare` (settings `openApi.httpVariables` override file `@vars`), Node
  `fetch` execution, report to the `open-api HTTP` output channel
- `src/wasm.ts` — shared `ensureWasm()` (`initSync` once) used by both
- `scripts/build.mjs` — esbuild CJS bundle; `vscode` stays external,
  `@open-api/wasm` is bundled, `open_api_wasm_bg.wasm` is copied to `dist/`
- `dist/` — build output (gitignored); `main` points here

## Commands

```bash
pnpm build:wasm   # first time: builds crates/open-api-wasm wasm (wasm-pack)
pnpm build        # esbuild bundle → dist/extension.js + open_api_wasm_bg.wasm
pnpm typecheck    # tsc --noEmit
pnpm lint         # eslint
pnpm package      # → build/extension-vscode-open-api.vsix
```

## Conventions

- Wasm init uses `initSync(bytes)` — never the default `init()`, which would try
  `fetch(new URL('open_api_wasm_bg.wasm', import.meta.url))` and fail in the CJS
  bundle.
- `package.json` `name` must be unscoped (`open-api-vscode`) — vsce rejects
  `@scope/*`.
- `vsce package` needs `--no-dependencies` (workspace `@open-api/wasm` is
  bundled, and npm can't resolve `workspace:*`), and the `--out` dir must exist
  first (`mkdir -p build`).
- `@types/vscode` must not exceed `engines.vscode` or vsce fails.
- `convert`/`convert_all`/`formats`/`openapi_info`/`http_parse`/`http_prepare`
  return JSON **strings**; empty `name`/`base_url`/`vars_json`/`request` args
  mean "unset". For `http_prepare`, `vars_json` is a JSON object of explicit
  variables (they override the file's `@vars`).

## Validation

- `pnpm typecheck`, `pnpm lint`, `pnpm build`, `pnpm package`.
