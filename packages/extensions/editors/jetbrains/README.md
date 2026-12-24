# open.api for JetBrains IDEs

IntelliJ Platform plugin for [open.api](https://github.com/hieudoanm/open.api) — convert
OpenAPI 3.x JSON/YAML specs into API client collections and HTML docs previews.
Kotlin, built with the `org.jetbrains.intellij` Gradle plugin.

## Features

- **Convert OpenAPI Spec** — `open.api → Convert OpenAPI Spec` converts the spec
  backing the current editor (or a file picked via dialog) into one of the
  client formats: postman, bruno, insomnia, hoppscotch, rest-client,
  thunder-client, yaak, hurl, kreya, curl — or `all`. Output lands in
  `open-api-collections/<format>/…` next to the spec file.
- **Preview OpenAPI Spec** — same flow for the docs-UI formats: swagger-ui,
  redoc, scalar, stoplight, rapidoc — or `all`. Output lands in
  `open-api-docs/<format>/…`.
- **List open.api Formats** — shows the client formats supported by the installed
  `open-api` CLI.
- **Configurable CLI path** — Settings → Tools → open.api.

## Requirements

- A JetBrains IDE 2024.3+ (IntelliJ IDEA Community, Ultimate, PyCharm, etc.).
- The `open-api` CLI on `PATH`, or set the path in Settings → Tools → open.api.
  Install it with `scripts/install.sh` from the
  [open.api repository](https://github.com/hieudoanm/open.api).

## Build & run

```bash
cd packages/extensions/editors/jetbrains
./gradlew runIde   # launches a sandbox IDE with the plugin installed
```

To build a distributable plugin zip:

```bash
./gradlew buildPlugin
```

Tests and the coverage gate (80% line/branch on the pure-Kotlin helpers):

```bash
./gradlew test koverVerify
```

The plugin targets the 2024.3 IntelliJ Platform (`IC`); adjust the platform
type/version in `build.gradle.kts` to match your IDE.

## Layout

```text
src/main/
├── resources/META-INF/plugin.xml     # services, configurable, actions
└── kotlin/com/openapi/idea/
    ├── OpenApiSettings*.kt               # CLI path setting (Settings → Tools → open.api)
    ├── OpenApiCli.kt                     # pure helpers: formats, arg building
    └── actions/OpenApiActions.kt         # convert/preview/list actions, runCli
```
