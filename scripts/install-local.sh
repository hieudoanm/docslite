#!/usr/bin/env bash
#
# install-local.sh — Build (if needed) and install docslite from this checkout.
#
# Unlike install.sh (which downloads a prebuilt release), this script always
# installs what the local working tree produces, making it suitable for
# development and testing local changes.
#
# Usage:
#   ./scripts/install-local.sh              # CLI (default)
#   ./scripts/install-local.sh --desktop    # native Rune desktop app
#   INSTALL_DIR=/usr/local/bin ./scripts/install-local.sh
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUNE_DIR="$REPO_ROOT/packages/apps/desktop/rune"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }

usage() {
  cat <<'EOF'
Usage: install-local.sh [--cli|--desktop]

  --cli       Build docslite and install the binary into $INSTALL_DIR
              (default; INSTALL_DIR defaults to ~/.local/bin)
  --desktop   Build the native Rune app and install
              "docslite Compass.app" into /Applications, then launch it
EOF
  exit "${1:-0}"
}

MODE=cli
for arg in "$@"; do
  case "$arg" in
    --cli)     MODE=cli ;;
    --desktop) MODE=desktop ;;
    -h|--help) usage 0 ;;
    *)         die "Unknown argument: $arg" ;;
  esac
done

install_desktop() {
  [ -f "$RUNE_DIR/scripts/install-local.sh" ] ||
    die "Rune installer not found: $RUNE_DIR/scripts/install-local.sh"
  bash "$RUNE_DIR/scripts/install-local.sh"
}

install_cli() {
  cd "$REPO_ROOT"

  BINARY="$REPO_ROOT/target/release/docslite"
  INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

  # --- Detect platform -------------------------------------------------------
  OS="$(uname -s)"
  ARCH="$(uname -m)"
  case "$ARCH" in
      x86_64 | amd64) ARCH="x86_64" ;;
      arm64 | aarch64) ARCH="aarch64" ;;
  esac
  OS_LOWER="$(echo "$OS" | tr '[:upper:]' '[:lower:]')"
  log "Detected platform: ${OS_LOWER}-${ARCH}"

  case "$OS_LOWER" in
      darwin | linux) ;;
      *)
          log "warning: untested platform '${OS}'; continuing anyway" >&2
          ;;
  esac

  # --- Ensure a fresh release build exists -----------------------------------
  needs_build=0
  if [[ ! -x "$BINARY" ]]; then
      needs_build=1
      log "No release build found at target/release/docslite"
  elif [[ Cargo.toml -nt "$BINARY" || Cargo.lock -nt "$BINARY" ]] \
      || [[ -n "$(find crates -type f -name '*.rs' -newer "$BINARY" -print -quit 2>/dev/null)" ]]; then
      needs_build=1
      log "Release build is stale (sources changed since last build)"
  fi

  if [[ "$needs_build" -eq 1 ]]; then
      if ! command -v cargo >/dev/null 2>&1; then
          die "cargo not found; install the Rust toolchain from https://rustup.rs"
      fi
      log "Building release binary (this may take a while)..."
      cargo build --release
  fi

  if [[ ! -x "$BINARY" ]]; then
      die "build finished but $BINARY is missing"
  fi

  # --- Install (always overwrite: force fresh install) ------------------------
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$BINARY" "$INSTALL_DIR/docslite"
  log "Installed docslite to $INSTALL_DIR/docslite"

  # A different `docslite` earlier on PATH would shadow this install. Warn
  # instead of silently installing a binary the user cannot reach.
  if command -v docslite >/dev/null 2>&1; then
      resolved="$(command -v docslite)"
      if [[ "$resolved" != "$INSTALL_DIR/docslite" ]]; then
          log "warning: \`docslite\` currently resolves to $resolved, not $INSTALL_DIR/docslite" >&2
          log "         reinstall with a directory earlier on PATH, e.g.:" >&2
          log "           INSTALL_DIR=\$HOME/bin ./scripts/install-local.sh" >&2
      fi
  else
      case ":$PATH:" in
          *":$INSTALL_DIR:"*) ;;
          *)
              log "warning: $INSTALL_DIR is not on PATH; add it or invoke $INSTALL_DIR/docslite directly" >&2
              ;;
      esac
  fi

  "$INSTALL_DIR/docslite" --version || true
}

case "$MODE" in
  cli)     install_cli ;;
  desktop) install_desktop ;;
esac
