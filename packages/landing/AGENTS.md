# AGENTS.md — packages/landing

Next.js 16 (App Router) static-export landing page + Tailwind CSS v4 + DaisyUI
5, deployed to GitHub Pages at `https://hieudoanm.github.io/docslite/` (project
site — `basePath: "/docslite"`, `assetPrefix` likewise in production).

## Commands

```bash
pnpm install
pnpm run dev      # dev server (basePath applies)
pnpm run build    # static export → out/ (uploaded to Pages by CI)
pnpm run lint
pnpm run test         # vitest
pnpm run test:coverage  # vitest + v8, 80% thresholds enforced
```

## Structure

- `src/app/layout.tsx` — metadata, fonts, and the global `Navbar`/`Footer` (all
  content passed as props).
- `src/app/page.tsx` — page content as data passed to the shared components.
- `src/app/downloads/page.tsx` — release binaries (`cli-docslite-<target>`) and
  the `scripts/install.sh` snippet.
- `src/app/docs/[[...slug]]/page.tsx` + `src/app/api/search-index/` — docs
  rendered from `md/docs/**/*.md` via `src/lib/docs.ts` (marked) and
  `src/lib/sections.ts`; `src/components/DocsSearch.tsx` is the client-side
  search box.
- `src/app/blog/` — blog index + `[slug]` rendered from `md/blog/**/*.md` via
  `src/lib/blog.ts` (reuses the docs.ts markdown helpers).
- `src/components/molecules/` — shared components (`Navbar`, `Hero`, `Features`,
  `CTA`, `Footer`, `SectionHead`, `Terminal`). These files are **byte-identical
  across all `hieudoanm/*/packages/landing` repos** — do not fork them; pass
  content via props instead.
- `src/app/globals.css` — Tailwind v4 imports + the custom DaisyUI
  `docslite-light`/`docslite-dark` themes.
- `public/` — `favicon.svg`, `logo.svg`, `robots.txt`, `humans.txt`, `llms.txt`,
  served under `/docslite/` in production.

## Conventions

- Keep `output: "export"` in `next.config.ts` — the site must build to static
  HTML in `out/`; no server features. The single exception is
  `src/app/api/search-index/route.ts` (`force-static`), which emits a static
  JSON search index for the docs pages at build time.
- `basePath`/`assetPrefix` are `/docslite` in production builds; `next/link` and
  metadata get it automatically, raw `<img src>` paths must include it (see the
  `LOGO` constant in `layout.tsx`).
- Themes are `docslite-light` and `docslite-dark` (dark default); `ThemeToggle`
  persists the choice in `localStorage` under `docslite-theme`.
- Fonts: Inter via `next/font`; mono stack for terminal/code only.
- Design follows the "AI unslop" rules: no filler badges, monospace only for
  code/commands, real CLI output in demos.
- Terminal output must reflect real `docslite` output — regenerate it if the CLI
  output format changes. Demo commands use the real subcommands (`insert`,
  `find`, `update`, `update-many`, `remove`, `count`) and the real `--db` global
  flag.

## Validation

`pnpm run lint` + `pnpm run typecheck` + `pnpm run test` (80% coverage) +
`pnpm run build` (static export must produce `out/`).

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
