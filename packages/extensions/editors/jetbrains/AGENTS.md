# AGENTS.md — packages/extensions/editors/jetbrains

JetBrains (IntelliJ Platform) plugin: **api → Convert/Preview OpenAPI Spec**
plus **api → Run .http Request**.
Kotlin, shells out to the `api` CLI — modeled on `mars/packages/extensions/editors/jetbrains`.

## Layout

- `src/main/kotlin/com/api/idea/ApiCli.kt` — pure helpers (format lists,
  `isSpecFileName`, `convertArgs`/`previewArgs`, `outputDirFor`). Keep it
  IDE-free so `ApiCliTest` covers it.
- `src/main/kotlin/com/api/idea/actions/ApiActions.kt` — notifications,
  `runCli` (ProcessBuilder off the EDT), spec picking (current editor file or
  file chooser), format picker (`Messages.showDialog`), and the three actions.
- `ApiSettings*.kt` — `api` CLI path persisted to `api.xml`
  (Settings → Tools → api).
- `RunHttpAction` — picks the current `.http`/`.rest` editor file or a
  file-chooser target, offers a request picker built from `###` names
  (`ApiCli.requestNames`), runs `api run <file> [-r name]`, shows the output
  in a dialog.
- `plugin.xml` — `com.api.idea`; `ToolsMenu` popup group `api`.

## Commands

```bash
./gradlew runIde        # sandbox IDE with the plugin installed
./gradlew buildPlugin   # → build/distributions/api-jetbrains-<version>.zip
./gradlew test          # JUnit4 tests
./gradlew koverVerify   # 80% line/branch gate on non-excluded classes
```

## Conventions

- The plugin requires the `api` CLI on PATH (or configured path); it does not
  embed `api-core`. The `.http` runner needs a CLI new enough to have `api run`. Client formats write `api-collections/<format>/…`,
  previews write `api-docs/<format>/…` — matching the CLI defaults.
- Kover excludes `com.api.idea.ApiSettings*` and `com.api.idea.actions.*`
  (IDE-bound); keep new pure logic in `ApiCli.kt` or another IDE-free class
  with tests to stay above the 80% gate.
- Gradle wrapper is committed; CI caches `~/.gradle` keyed on
  `**/*.gradle*` + wrapper properties.

## Validation

- `./gradlew test koverVerify` must pass before packaging.
