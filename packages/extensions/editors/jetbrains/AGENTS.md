# AGENTS.md — packages/extensions/editors/jetbrains

JetBrains (IntelliJ Platform) plugin: **open.api → Convert/Preview OpenAPI Spec**
plus **open.api → Run .http Request**.
Kotlin, shells out to the `open-api` CLI — modeled on `mars/packages/extensions/editors/jetbrains`.

## Layout

- `src/main/kotlin/com/openapi/idea/OpenApiCli.kt` — pure helpers (format lists,
  `isSpecFileName`, `convertArgs`/`previewArgs`, `outputDirFor`). Keep it
  IDE-free so `OpenApiCliTest` covers it.
- `src/main/kotlin/com/openapi/idea/actions/OpenApiActions.kt` — notifications,
  `runCli` (ProcessBuilder off the EDT), spec picking (current editor file or
  file chooser), format picker (`Messages.showDialog`), and the three actions.
- `OpenApiSettings*.kt` — `open-api` CLI path persisted to `open-api.xml`
  (Settings → Tools → open.api).
- `RunHttpAction` — picks the current `.http`/`.rest` editor file or a
  file-chooser target, offers a request picker built from `###` names
  (`OpenApiCli.requestNames`), runs `open-api run <file> [-r name]`, shows the output
  in a dialog.
- `plugin.xml` — plugin id `io.github.hieudoanm.openapi.idea` (Kotlin package
  `com.openapi.idea`); `ToolsMenu` popup group `open.api`.

## Commands

```bash
./gradlew runIde        # sandbox IDE with the plugin installed
./gradlew buildPlugin   # → build/distributions/open-api-jetbrains-<version>.zip
./gradlew test          # JUnit4 tests
./gradlew koverVerify   # 80% line/branch gate on non-excluded classes
```

## Conventions

- The plugin requires the `open-api` CLI on PATH (or configured path); it does not
  embed `open-api-core`. The `.http` runner needs a CLI new enough to have `open-api run`. Client formats write `open-api-collections/<format>/…`,
  previews write `open-api-docs/<format>/…` — matching the CLI defaults.
- Kover excludes `com.openapi.idea.OpenApiSettings*` and `com.openapi.idea.actions.*`
  (IDE-bound); keep new pure logic in `OpenApiCli.kt` or another IDE-free class
  with tests to stay above the 80% gate.
- Gradle wrapper is committed; CI caches `~/.gradle` keyed on
  `**/*.gradle*` + wrapper properties.

## Validation

- `./gradlew test koverVerify` must pass before packaging.
