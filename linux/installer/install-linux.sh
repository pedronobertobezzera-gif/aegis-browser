#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_SRC=""
if [[ -f "$SCRIPT_DIR/aegis-browser" ]]; then
  BIN_SRC="$SCRIPT_DIR/aegis-browser"
elif [[ -f "$SCRIPT_DIR/../target/release/aegis-browser" ]]; then
  BIN_SRC="$SCRIPT_DIR/../target/release/aegis-browser"
else
  echo "Error: aegis-browser binary not found. Run 'cargo build --release' first."
  exit 1
fi

ICON_SRC=""
if [[ -f "$SCRIPT_DIR/aegis_logo.png" ]]; then
  ICON_SRC="$SCRIPT_DIR/aegis_logo.png"
elif [[ -f "$SCRIPT_DIR/../assets/aegis_logo.png" ]]; then
  ICON_SRC="$SCRIPT_DIR/../assets/aegis_logo.png"
fi

BIN_DIR="$HOME/.local/bin"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
APP_DIR="$HOME/.local/share/applications"

mkdir -p "$BIN_DIR" "$ICON_DIR" "$APP_DIR"

install -m 755 "$BIN_SRC" "$BIN_DIR/aegis-browser"
if [[ -n "$ICON_SRC" ]]; then
  install -m 644 "$ICON_SRC" "$ICON_DIR/aegis-browser.png"
fi

cat > "$APP_DIR/aegis-browser.desktop" <<EOF
[Desktop Entry]
Version=1.0
Name=Aegis Browser
GenericName=Web Browser
Comment=Ultra-lightweight native Linux browser built in Rust
Exec=$BIN_DIR/aegis-browser %U
Icon=aegis-browser
Terminal=false
Type=Application
Categories=Network;WebBrowser;
MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;
StartupNotify=true
StartupWMClass=aegis-browser
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" || true
fi

echo "Aegis Browser installed successfully!"
echo "  Binary:  $BIN_DIR/aegis-browser"
echo "  Desktop: $APP_DIR/aegis-browser.desktop"
echo ""
echo "To set as default browser:"
echo "  xdg-settings set default-web-browser aegis-browser.desktop"
