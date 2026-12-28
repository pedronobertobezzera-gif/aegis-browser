#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${1:-1.4}"
ARCH="$(uname -m)"
DIST_DIR="$ROOT_DIR/dist"
STAGE_DIR="$DIST_DIR/stage"
OUT_TAR="$DIST_DIR/AegisBrowser-v${VERSION}-Linux-${ARCH}.tar.gz"

if [[ ! -f "$ROOT_DIR/target/release/aegis-browser" ]]; then
  echo "Building release binary..."
  (cd "$ROOT_DIR" && cargo build --release)
fi

rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR"

install -m 755 "$ROOT_DIR/target/release/aegis-browser" "$STAGE_DIR/aegis-browser"
install -m 755 "$ROOT_DIR/installer/install-linux.sh" "$STAGE_DIR/install-linux.sh"
install -m 755 "$ROOT_DIR/installer/uninstall-linux.sh" "$STAGE_DIR/uninstall-linux.sh"
install -m 644 "$ROOT_DIR/assets/aegis_logo.png" "$STAGE_DIR/aegis_logo.png"

tar -czf "$OUT_TAR" -C "$STAGE_DIR" .
rm -rf "$STAGE_DIR"

SIZE="$(du -h "$OUT_TAR" | cut -f1)"
echo "Package ready: $OUT_TAR ($SIZE)"
