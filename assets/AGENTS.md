# AGENTS.md — assets

Rules for working in `assets/`.

## Structure

- `branding/svg/*.svg` are the canonical logo/OG sources. `branding/png/` is
  generated output — never edit PNGs directly.
- `demo/svg/demo.svg` is the animated terminal demo (SMIL `<animate>`);
  `demo/svg/terminal.svg` is its static final frame. `demo/png/` and `demo/gif/`
  are generated.

## Commands

```bash
./assets/svg-to-png.sh            # regenerate PNGs (requires rsvg-convert)
./assets/sync-assets.sh           # copy branding into packages/landing/public/
```

`demo.gif` has no in-repo generator — flag to the user that it needs
regeneration when `demo.svg` changes.

## Conventions

- Terminal/demo text must match real `docslite` behaviour:
  - Commands use the global flag first:
    `docslite --db demo.db.json insert users '{"name":"ada","age":30}'` then
    `find`/`update-many`.
  - `--version` output is `docslite <ver>` (no build timestamp).
  - Subcommands: `insert`, `find`, `update`, `update-many`, `remove`, `count`;
    JSON args accept `-` for stdin.
- Keep the demo dark-terminal aesthetic: `#0b0b0b` background, `#141414` window,
  `#ff8a5c` prompt, `#7dd3a8` success, mono font stack.
- `og.svg` is 1280x640 (2:1); `logo.svg` is a 420x420 mark (Phosphor
  `PiDatabase` glyph on `#75C99A`) that renders as the site favicon.

## Validation

Regenerated PNGs committed alongside the SVG change; landing assets in sync
after `sync-assets.sh`.

## Brand mark

- The logo/favicon glyph must come from a **`react-icons/pi` (Phosphor) icon
  SVG** — the same icon set the landing page uses — not a hand-drawn path. Keep
  the existing background/stroke styling when swapping glyphs.
