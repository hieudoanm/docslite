#!/usr/bin/env bash
# Install docslite via curl.
#
#   curl -fsSL https://raw.githubusercontent.com/hieudoanm/docslite/master/scripts/install.sh | sh
#
# Options (environment variables):
#   DOCSLITE_MODE   install-local.sh mode (default: cli; also desktop)
#   DOCSLITE_REF    git ref for source installs (default: master)
#   INSTALL_DIR     CLI binary directory (default: ~/.local/bin)
#
# Non-cli modes need the full source tree, so they download the GitHub
# archive at DOCSLITE_REF and build locally (requires a Rust toolchain).
set -euo pipefail

REPO="hieudoanm/docslite"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
MODE="${DOCSLITE_MODE:-cli}"
REF="${DOCSLITE_REF:-master}"

# --- Non-CLI modes: fetch source and delegate to install-local.sh ------------
if [ "$MODE" != "cli" ]; then
  command -v curl >/dev/null 2>&1 || { echo "curl not found" >&2; exit 1; }
  command -v tar >/dev/null 2>&1 || { echo "tar not found" >&2; exit 1; }

  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT

  BASE="https://github.com/${REPO}"
  ARCHIVE="$BASE/archive/refs/heads/$REF.tar.gz"
  # Tags live under refs/tags, not refs/heads — probe both.
  if ! curl -fsSL -o /dev/null "$ARCHIVE" 2>/dev/null; then
    ARCHIVE="$BASE/archive/refs/tags/$REF.tar.gz"
  fi

  echo "Installing docslite ($MODE) from $REPO @ $REF..."
  curl -fsSL "$ARCHIVE" -o "$TMP/src.tar.gz" || {
    echo "download failed: $ARCHIVE" >&2
    exit 1
  }
  tar -xzf "$TMP/src.tar.gz" -C "$TMP"
  SRC="$(find "$TMP" -mindepth 1 -maxdepth 1 -type d | head -1)"
  [ -n "$SRC" ] || { echo "could not unpack archive" >&2; exit 1; }

  bash "$SRC/scripts/install-local.sh" "--$MODE"
  exit 0
fi

echo "Installing docslite..."

# Try to download prebuilt binary if available
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64 | amd64) ARCH="x86_64" ;;
  arm64 | aarch64) ARCH="aarch64" ;;
esac

case "$OS" in
  linux)  TRIPLE="${ARCH}-unknown-linux-gnu" ;;
  darwin) TRIPLE="${ARCH}-apple-darwin" ;;
  *)      TRIPLE="${ARCH}-pc-windows-msvc" ;;
esac

BINARY_URL="https://github.com/${REPO}/releases/latest/download/cli-docslite-${TRIPLE}"
[[ "$OS" != "linux" && "$OS" != "darwin" ]] && BINARY_URL="${BINARY_URL}.exe"
TMP_BIN="$(mktemp -t docslite.XXXXXX)"
trap 'rm -f "$TMP_BIN"' EXIT

if command -v curl >/dev/null 2>&1; then
  if curl -fsSL --connect-timeout 15 --retry 3 -o "$TMP_BIN" "$BINARY_URL" 2>/dev/null \
      && [ -s "$TMP_BIN" ]; then
    chmod +x "$TMP_BIN"
    mkdir -p "$INSTALL_DIR"
    install -m 0755 "$TMP_BIN" "$INSTALL_DIR/docslite" 2>/dev/null \
      || mv "$TMP_BIN" "$INSTALL_DIR/docslite"
    echo "docslite installed to $INSTALL_DIR/docslite"
    "$INSTALL_DIR/docslite" --version || true
    exit 0
  fi
fi

# Fallback: build from source with cargo
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust toolchain not found. Please install Rust from https://rustup.rs"
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR" "$TMP_BIN"' EXIT
cd "$TMP_DIR"
git clone --depth 1 "https://github.com/${REPO}.git" docslite
cd docslite
cargo build --release
mkdir -p "$INSTALL_DIR"
install -m 0755 target/release/docslite "$INSTALL_DIR/docslite"
echo "docslite installed to $INSTALL_DIR/docslite"
"$INSTALL_DIR/docslite" --version || true
