# packages/apps/desktop

Native desktop applications for docslite — one app per leaf directory, each
self-contained (own docs, scripts and build setup).

| App              | Stack                                                       | What it is                                                                                                                                   |
| ---------------- | ----------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| [`rune/`](rune/) | Rust + [Rune](https://github.com/anomalyco/rune) + rune-kit | **Docslite Desktop** — MongoDB-Compass-style database browser: collections sidebar, query bar, sortable document table, JSON document editor |

## Conventions

- The `rune/` app is a standalone Cargo crate (`docslite-compass`) **excluded
  from the root workspace** — Rune is git-pinned and it carries its own
  `Cargo.lock`. Build/test inside `rune/`; see its `AGENTS.md`.
- It consumes `docslite-core` (`crates/docslite-core`, lib name `docslite`) as a
  path dependency — all database logic stays in the core crate.
- `scripts/package-app.sh` stages a `.app` bundle (dock icon rendered from
  `assets/branding/svg/logo.svg`); `scripts/install-local.sh` installs it to
  `/Applications`. From the repo root: `./scripts/install-local.sh --desktop`.
- `scripts/screenshot.py` captures app windows to `rune/screenshots/` (needs
  `uv run --with pyobjc-framework-Quartz` and Screen Recording permission).
