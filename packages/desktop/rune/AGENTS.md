# packages/desktop/rune — open.api Desktop

Native Postman-style HTTP client built with Rune + rune-kit. No webview.
The app reuses `open-api-core`'s `.http` parser and `{{variable}}` preparation and
`open-api-mcp::http_exec` for the ureq transport.

## Commands

```sh
cargo run                         # the app
cargo run -- request.http         # load the first request in a .http file
cargo test                        # pure model/state tests
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
python3 e2e/capture.py              # headless light/dark screenshots
```

## Structure

- `src/model.rs` — pure helpers: header text parsing, request preparation,
  response snapshots/history entries, `.http` serialization, display helpers.
- `src/state.rs` — `State`: text-edit models, method/tabs/history/response,
  `.http` open/save actions, theme mode, layout measurements, global keys.
- `src/client.rs` — background HTTP execution through `rune::task::spawn` and
  `AppHandle::update_if`; `request_id` guards against stale responses.
- `src/theme.rs` — Linear palette shared with the sibling Rune apps.
- `src/view.rs` — top bar, history sidebar, method/URL/send row, request
  Body/Headers/Variables pane, response Body/Headers pane.
- `src/main.rs` — thin `AppSpec` entry; positional `.http` path.
- `tests/` — headless tests only; no inline `#[cfg(test)]` modules.
- `e2e/capture.py` — Rune `--snap` screenshot scenarios (headless; no Screen
  Recording permission), with mock `.http` input in `e2e/fixtures/` and output
  under `e2e/screenshots/{light,dark}/`.

## Conventions

- Standalone crate: listed in the root workspace `exclude`, own committed
  `Cargo.lock`; Rune and rune-kit pin the same git revision and must be updated
  together.
- Keep networking off the UI thread. Do not duplicate transport logic here —
  use `open-api-mcp::http_exec::execute`.
- Keep parsing/preparation pure in `model.rs`; use `open-api-core` rather than
  reimplementing `{{variable}}` substitution or `.http` grammar.
- Dependency versions are pinned exactly, matching the root repository style.
- Keep the 14pt top spacer in `view.rs`; it clears the macOS traffic lights.

## Validation

`cargo test`, `cargo clippy --all-targets -- -D warnings`, and
`cargo fmt -- --check` pass from this directory. `python3 e2e/capture.py`
passes all screenshot scenarios and refreshes the committed PNGs.
