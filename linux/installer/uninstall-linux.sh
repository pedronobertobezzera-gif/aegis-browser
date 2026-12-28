#!/usr/bin/env bash
set -euo pipefail

rm -f "$HOME/.local/bin/aegis-browser"
rm -f "$HOME/.local/share/applications/aegis-browser.desktop"
rm -f "$HOME/.local/share/icons/hicolor/256x256/apps/aegis-browser.png"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" || true
fi

echo "Aegis Browser uninstalled. User profile data in ~/.config/aegis-browser (or ~/.local/share) was preserved."
