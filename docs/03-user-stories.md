# 03 — User Stories

- **As an API developer**, I want to turn `openapi.yaml` into a Postman
  collection with one command so I can start testing immediately.
  _Acceptance:_ `open-api convert spec.yaml --format postman --out out/` produces
  a collection that imports cleanly.
- **As a tech writer**, I want browsable HTML docs generated from the same
  spec so documentation never drifts from the API.
  _Acceptance:_ `open-api preview spec.yaml --format all` emits five static doc
  sites.
- **As an automation author**, I want the converter behind MCP/stdio or WASM
  so scripts and editors reuse the exact same engine.
  _Acceptance:_ MCP `tools/list` exposes the conversion tools; the landing
  web apps produce identical output to the CLI.
- **As a maintainer**, I want `examples.sh` to regenerate committed samples
  so format changes are reviewable in a diff.
