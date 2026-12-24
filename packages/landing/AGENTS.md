# AGENTS.md — open.api landing page

Next.js 16 (App Router) static-export site + Tailwind CSS v4 + DaisyUI, deployed
to GitHub Pages at `https://hieudoanm.github.io/open.api` (project site —
`basePath: "/open.api"`). See the root `AGENTS.md` for repository-wide
conventions.

## Layout

- `src/app/page.tsx` — landing page (hero, features, output-format cards,
  quickstart terminals, CTA, footer)
- `src/app/app/` — browser apps hub (`/app/`) linking to:
  - `app/converter/` (`/app/converter/`) — paste/drop OpenAPI specs and download
    converted API client files (10 formats) via the WASM build of
    `open-api-core`
  - `app/previewer/` (`/app/previewer/`) — paste/drop OpenAPI specs and
    download/preview standalone HTML docs (Swagger UI, ReDoc, Scalar, Stoplight
    Elements, RapiDoc) via the same WASM build
  - `app/converter.tsx`, `app/previewer/previewer.tsx`, `app/shared.ts` — the
    client components behind those routes
- `@open-api/wasm` — workspace dependency backed by `crates/open-api-wasm`; its
  generated `pkg/` bindings are gitignored and built with `make build-wasm`
  (needs the `wasm32-unknown-unknown` Rust target and `wasm-bindgen` CLI)
- `src/app/docs/[[...slug]]/page.tsx` — docs catch-all; renders every Markdown
  file under `docs/` as a static page at `/open.api/docs/<path>/`
- `src/app/globals.css` — `@import 'tailwindcss'` + official plugins only:
  `@tailwindcss/typography` for docs prose and DaisyUI with a custom `open-api`
  theme (monochrome `primary`, see Styling below)
- `src/lib/docs.ts` — Markdown → HTML pipeline (`marked`), relative-link
  rewriting to `/open.api/docs/*`, GitHub-style heading ids
- `docs/` — documentation source
- `public/` — static assets served under `/open.api/`
- `src/app/icon.svg`, `src/app/favicon.ico` — Next metadata file conventions

## Commands

```sh
cd packages/landing
pnpm install
pnpm run dev     # dev server (basePath applies: /open.api/)
pnpm run build   # static export → out/ (uploaded to Pages by CI)
pnpm run lint && pnpm run typecheck && pnpm run test
pnpm run test:coverage   # vitest + v8 coverage; thresholds 80% (stmts/branch/funcs/lines)

# rebuild the wasm package consumed by /app (from repo root or crates/open-api-wasm)
pnpm --filter @open-api/wasm run build:wasm
```

## Conventions

- **Fonts:** Inter (sans) via `next/font` (`--font-inter`); mono stack
  `ui-monospace, 'SF Mono', SFMono-Regular, Menlo, Consolas, monospace`. Do not
  add other typefaces.
- **Keep `output: "export"`** — the site must build to static HTML; no server
  features, no API routes, no `next/image` optimization.
- **`basePath`/`assetPrefix` are `/open.api` in production only** (`''` in dev —
  see `next.config.ts`). `next/link` and metadata get it automatically; raw
  `<a href>` and generated HTML links must include it via the
  `process.env.NODE_ENV === 'production' ? '/open.api' : ''` pattern (see
  `BASE_PATH` in `src/lib/docs.ts`, `INDEX_URL` in
  `src/components/molecules/DocsSearch.tsx` → `/open.api/api/search-index`).
- **Always use `next/link` `Link` for internal navigation**, never raw `<a>` —
  raw `<a>` skips basePath handling and client-side routing. `<a>` is only for
  external links (`target="_blank" rel="noreferrer"`).
- **DaisyUI + Tailwind v4** — `globals.css` has only `@import 'tailwindcss'`
  plus official plugins; the `open-api-light`/`open-api-dark` themes (set via
  `data-theme` on `<html>`) are monochrome (white-ish/black-ish greys, shared
  with obrian; red reserved for `error` only, buttons fully rounded and flat via
  `--radius-selector: 9999px` + `--depth: 0`). Use DaisyUI components (`btn`,
  `badge`, `card`) and theme tokens (`bg-base-100`, `text-base-content`,
  `text-primary`, `bg-primary/10`) — no custom CSS.
- **Docs are Markdown**, rendered at build time — no MDX, no client JS. Links
  between docs use relative `.md` paths; `src/lib/docs.ts` rewrites them. Links
  escaping the docs tree are pointed at the GitHub repo blob.
- **Pin dependency versions** in `package.json`; CI runs
  `pnpm install --frozen-lockfile` against `pnpm-lock.yaml` — commit lockfile
  changes.
- **Deploy:** CI builds `out/` and uploads via `upload-pages-artifact` +
  `deploy-pages` (see `.github/workflows/ci-landing.yaml`).
- **Coverage:** keep test coverage at or above 80% for new and changed code —
  `pnpm run test:coverage` enforces 80% on statements, branches, functions and
  lines (vitest v8 thresholds in `vitest.config.ts`).

## Validation

- `pnpm run lint`, `pnpm run typecheck`, `pnpm run test`, `pnpm run build` — the
  same checks CI runs before the Pages deploy.

## Footer

The footer follows the shared contract via
`src/components/molecules/Footer.tsx`: `© {year} {repo-name}` (lowercase repo
name, `new Date().getFullYear()`), a one-line tagline/license descriptor, and a
right-aligned `<nav aria-label="Footer">` with exactly two links — `GitHub`
(repo root) and `README` (`<repo>#readme`), both
`target="_blank" rel="noreferrer"`. Reuse the component on every page that shows
a footer.

## Features & CTA sections

The landing page composes `Features` and `CTA` components (same directory as
`Footer`). Features: centered head (h2 + supporting p), responsive card grid,
card = icon chip + h3 + p. CTA: alt/surface background, centered h2 + p, primary
action button plus at most one ghost button. Keep copy and link targets
per-repo; keep the structure shared.

## Styling

Tailwind CSS only. `globals.css` contains just `@import 'tailwindcss';` plus
official plugins (`@tailwindcss/typography` for docs prose, DaisyUI). No
`@theme`, `@layer`, `@utility`, or custom selectors — style with utilities in
`className`. Inter comes from `next/font` `className` on `<html>`; smooth scroll
uses `scroll-smooth motion-reduce:scroll-auto`. Markdown-rendered HTML gets
utility classes emitted by `src/lib/docs.ts`, never custom CSS. Inline
`style={{}}` is only for genuinely dynamic values.

## Assets

`public/` is **generated output** — never edit brand assets here. The canonical
sources live in `assets/branding/svg/` at the repo root; run
`assets/sync-assets.sh` to copy `logo.svg`, render `og.png` (1200×630) and
rebuild `favicon.ico` into `public/`. `src/app/icon.svg` and
`public/favicon.svg` mirror `logo.svg` — keep them in sync manually.
`assets/svg-to-png.sh` regenerates all `*/png/` outputs after SVG edits.

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may
all differ from your training data. Read the relevant guide in
`node_modules/next/dist/docs/` (resolved from this file's directory; in
monorepos the `next` package may not be visible from the repo root) before
writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at
`node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a
diff only re-creates the uncommitted change; committing it with your work keeps
the tree clean.

<!-- END:nextjs-agent-rules -->

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during
`next dev` or `next build` are part of the `experimental.agentUpgrade` workflow.
Follow these reminders' instructions while respecting user instructions
declining upgrades.

<!-- END:nextjs-agent-upgrade -->
