# api — Product Specification

Product strategy · Functional requirements · Architecture · Data model ·
Delivery roadmap

> This document is the product-strategy source. The normative implementation set
> is [`00`–`12`](#normative-documents). Where this document and the numbered
> documents disagree on implementation detail, the numbered documents govern.

## Normative documents

| #   | Document                                                 | Governs                                                      |
| --- | -------------------------------------------------------- | ------------------------------------------------------------ |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                                     |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional/non-functional requirements                       |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behaviour                                       |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios                          |
| 04  | [`04-architecture.md`](04-architecture.md)               | Module boundaries, conversion pipeline, crate graph          |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Intermediate collection model, format schemas                |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | CLI contract: commands, flags, exit codes, errors            |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Landing site, web apps, editor extension UX                  |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy                   |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria                   |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                                         |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, releases, GitHub Pages, installers                       |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: monitoring, security, rollback, recovery         |

---

## 1. Product vision

`api` converts OpenAPI 3.x specifications into ready-to-import API client
collections (Postman, Bruno, Insomnia, Hoppscotch, REST Client, Thunder
Client, Yaak, Hurl, Kreya, curl) and standalone browsable API documentation
(Swagger UI, ReDoc, Scalar, Stoplight Elements, RapiDoc). One Rust core powers
a CLI, an MCP server, editor extensions, and no-install browser apps.

## 2. Target users

| Persona         | Primary need                                  | Desired outcome                              |
| --------------- | --------------------------------------------- | -------------------------------------------- |
| API developer   | Test an API without hand-building collections | One command → importable collection          |
| Tech writer     | Publish browsable API docs                    | Standalone HTML doc site from a spec         |
| LLM/agent user  | Convert specs programmatically                | MCP tools / WASM in-editor conversion        |

## 3. Scope and priorities

- **P0** — `api convert` for all ten client formats; `api preview` doc sites.
- **P1** — MCP server, editor extensions, browser apps, batch/stdin workflows.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — Convert a spec

1. `api convert openapi.yaml --format postman --out ./collections`
2. Import the generated collection into the client.

### Journey B — Publish docs

1. `api preview openapi.yaml --format all --out ./docs`
2. Host the generated static HTML anywhere.

## 6. Application structure

| Surface        | Purpose                                              |
| -------------- | ---------------------------------------------------- |
| `api` CLI      | Convert specs → collections/docs; stdin/stdout aware |
| `api-mcp`      | MCP stdio JSON-RPC server over `api-core`            |
| `@api/wasm`    | WASM bindings → landing web apps + editor extensions |
| Landing `/app` | No-install converter and previewer in the browser    |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) and [`architecture.md`](architecture.md).

## 8. Current implementation status

All ten client formats and five doc formats are implemented; CLI, MCP,
WASM, three editor extensions, and two browser apps ship from one core.

## 9. Non-functional requirements

See [`01-requirements.md`](01-requirements.md).

## 10. Design and UX

See [`07-ui-ux-design.md`](07-ui-ux-design.md).

## 11. Testing strategy

See [`09-testing-strategy.md`](09-testing-strategy.md).

## 12. Deployment

See [`11-deployment.md`](11-deployment.md) and [`12-operations.md`](12-operations.md).

## 13. Contributing

See [`CONTRIBUTING.md`](../CONTRIBUTING.md) and [`AGENTS.md`](../AGENTS.md).

## 14. License

See [LICENSE](../LICENSE) (MIT).
