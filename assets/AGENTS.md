# AGENTS.md — assets

Canonical branding and demo media for open.api.

## Layout

- `branding/svg/*.svg` — canonical logo/OG sources; `branding/png/` is
  generated output, never edit PNGs directly.
- `demo/svg/demo.svg` — animated terminal demo (SMIL `<animate>`);
  `demo/svg/terminal.svg` is its static final frame; `demo/png/` and
  `demo/gif/` are generated.
- `svg-to-png.sh` — renders `*/svg/*` → `*/png/*` (requires `rsvg-convert`).
- `sync-assets.sh` — publishes branding into `packages/landing/public/`.

## Commands

```bash
assets/svg-to-png.sh     # after editing any SVG
assets/sync-assets.sh    # after editing branding SVGs
```

## Conventions

- After editing an SVG: run `svg-to-png.sh`, then `sync-assets.sh` if the
  SVG feeds the landing page (`branding/*`).
- `demo.gif` has no in-repo generator — flag to the user that it needs
  regeneration when `demo.svg` changes.
- Terminal/demo text must match real `open-api` behaviour:
  - Commands: `open-api convert <input> [-o dir] [-f formats] [--name] [--base-url]`,
    `open-api formats`, `open-api --version`. Input is a file path or `-` for stdin —
    there is **no URL fetching**.
  - `-f/--format` takes a comma-separated list (`postman,bruno,…`) or `all`;
    default is `postman`.
  - Output lands in `<out>/<format>/…` (default `./open-api-collections`); `wrote …`
    diagnostics go to stderr.
- Keep the demo dark-terminal aesthetic: `#0b0b0b` background, `#141414`
  window, `#93c5fd` prompt (blue, matching the `open-api` theme), `#7dd3a8`
  success, mono font stack.
- `og.svg` is 1280x640 (2:1); `logo.svg` is a 512x512 badge using the
  Phosphor file/arrow glyph on white. In SVG text, keep the font stack
  quote-free: ImageMagick's SVG renderer fails on quoted family names, so
  `favicon.ico` is built via `rsvg-convert` → PNG → `magick` instead of
  rendering the SVG directly.

## Validation

- Re-run both scripts after SVG edits and confirm the generated PNGs/GIF
  targets are refreshed before committing.

## Brand mark

- The logo/favicon glyph must come from a **`react-icons/pi` (Phosphor) icon
  SVG** — the same icon set the landing page uses — not a hand-drawn path.
  Keep the existing background/stroke styling when swapping glyphs.
