# 00 — Overview

Product vision and scope for `open-api`.

- **What it is:** an OpenAPI 3.x → API-client-collection and API-docs
  converter. Input is a JSON/YAML spec (file or stdin); output is an
  importable collection archive or standalone HTML documentation.
- **Why it exists:** hand-rolled Postman/Bruno imports are tedious and error
  prone; `open-api` generates them deterministically from the spec.
- **Surfaces:** Rust CLI (`open-api`), MCP server (`open-api-mcp`), WASM package
  (`@open-api/wasm`) consumed by a Next.js landing site with `/app/converter` and
  `/app/previewer`, and editor extensions for VS Code, Zed, and JetBrains.
- **Scope boundary:** OpenAPI 3.x only; conversion is offline and
  deterministic — no network calls, no telemetry.
