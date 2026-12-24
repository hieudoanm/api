# open.api Desktop

A small native HTTP client (a simple Postman-style request composer) built with
Rust, Rune, and rune-kit. It reuses `open-api-core`'s `.http` parser and
`{{variable}}` resolution, and `open-api-mcp`'s ureq transport.

```sh
cargo run                         # the app
cargo run -- request.http         # load the first request in a .http file
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
python3 e2e/capture.py              # headless light/dark screenshots
```

Features: method/URL composer, headers, body, `KEY=value` variables, async send,
formatted response body/headers, in-memory history, and `.http` open/save.

Headless e2e screenshots live in `e2e/screenshots/{light,dark}/` and use Rune's
`--snap` renderer, so no Screen Recording permission or real display is needed.
