# 11 — Deployment

## Binary releases

CI (`cli-build` job) builds release binaries on push to `master` for:

| Target         | Artifact                                  |
| -------------- | ----------------------------------------- |
| macOS arm64    | `cli-docslite-aarch64-apple-darwin`       |
| macOS x86_64   | `cli-docslite-x86_64-apple-darwin`        |
| Linux x86_64   | `cli-docslite-x86_64-unknown-linux-gnu`   |
| Windows x86_64 | `cli-docslite-x86_64-pc-windows-msvc.exe` |

The `release` job recreates the `latest` GitHub release from `RELEASE.md` on
every master push.

## Installers

- `scripts/install.sh` — downloads the matching prebuilt binary from the
  `latest` release into `~/.local/bin` (falls back to `cargo install --git` …
  `docslite-cli` when no binary matches).
- `scripts/install-local.sh` — builds from the checkout and installs; used for
  development.

## Landing page

`packages/landing` is a Next.js static export (`out/`). CI runs
typecheck/lint/build, uploads `out/` as a Pages artifact on master, and
`landing-deploy` publishes it to `https://hieudoanm.github.io/docslite/`
(`basePath: /docslite` in production builds).

Requires GitHub Pages enabled on the repo (Actions → Pages → GitHub Actions
source), same as the sibling repos.
