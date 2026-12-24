# 07 — UI/UX Design

- **Landing site** (`packages/landing`, Next.js static export at
  `/open.api`): marketing pages plus `/app/converter` and `/app/previewer` —
  no-install web apps that run the WASM build entirely client-side.
- **Web apps:** file picker or paste-spec input → format selector →
  generated output preview/download. All conversion happens in the browser;
  nothing is uploaded.
- **Editor extensions:** VS Code/Zed/JetBrains panels invoke the same
  engine (WASM or CLI) and write collections into the workspace.
- **Design system:** shared DaisyUI theme consistent with the other
  `hieudoanm/*` landing sites.
