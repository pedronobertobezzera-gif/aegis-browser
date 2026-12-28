<div align="center">
  <img src="assets/aegis_logo.png" alt="Aegis Browser Logo" width="112" height="112" />
  <h1>Aegis Browser — Linux Edition</h1>
  <p><strong>Ultra-lightweight native Linux browser built in Rust + GTK3 + WebKitGTK 4.1.</strong></p>
  <p>
    Built-in AdBlock, YouTube SponsorBlock, Encrypted Password Vault, Split View, 8-connection downloads, and 6 UI languages — with native Wayland &amp; X11 support.
  </p>

  <p>
    <img src="https://img.shields.io/badge/release-v1.4.0-10b981?style=flat-square" alt="Release v1.4.0" />
    <img src="https://img.shields.io/badge/built%20with-Rust-f97316?style=flat-square" alt="Built with Rust" />
    <img src="https://img.shields.io/badge/platform-Linux%20(Wayland%20%2F%20X11)-0ea5e9?style=flat-square" alt="Linux Wayland / X11" />
    <img src="https://img.shields.io/badge/engine-WebKitGTK%204.1-6366f1?style=flat-square" alt="WebKitGTK 4.1" />
    <img src="https://img.shields.io/badge/license-MIT-3f3f46?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## Why Aegis Browser on Linux?

Instead of bundling a 200+ MB Chromium/Electron runtime, **Aegis Browser — Linux Edition** links directly to your distribution's native **GTK3 + WebKitGTK 4.1** libraries, resulting in a single tiny native Rust binary with low RAM usage and native **Wayland & X11** support.

Looking for the Windows edition? See [aegis-browser](https://github.com/pedronobertobezzera-gif/aegis-browser).

---

## Features

- **6 Built-in UI Languages**: instant live switching (no restart) between **English**, **Português (Brasil)**, **Español**, **Français**, **Deutsch**, and **日本語**.
- **Built-in AdBlock & Privacy**: blocks trackers/ads, cosmetic CSS filtering, auto-hides cookie banners, strips URL tracking parameters (`utm_*`, `fbclid`, `gclid`), and includes **YouTube SponsorBlock**.
- **True Ephemeral Incognito**: powered by `WebContext::new_ephemeral()` — zero history or cookies written to disk.
- **Lazy Session Restore & Auto-Suspend**: background tabs consume zero WebView memory until activated.
- **8-Connection Download Accelerator**: segmented `HTTP Range` downloads with persistent history, executable risk warnings (`.sh`, `.AppImage`, `.deb`, `.rpm`, `.run`, etc.), and a manual *"Download anyway"* override.
- **Encrypted Local Password Vault**: Encrypt-then-MAC (`SHA-256-CTR + HMAC-SHA256`) using a per-user `0600` master keyfile — never stored in plaintext, with CSV import and 1-click autofill.
- **Native Linux Integration**: `xdg-open` file/folder actions, `xdg-settings` default browser registration, `.desktop` launcher entry, GTK clipboard screenshots (`Ctrl+V`), and auto-import from Linux Chrome, Chromium, Brave, Firefox, Vivaldi, Opera, and Flatpak browsers.
- **Power Features**: Split View, `Shift + Click` Link Peek, Workspaces, Command Palette (`Ctrl+K`), per-tab volume (`0%–200%`), 1-click Picture-in-Picture, 14-language page translator, per-site Dark Mode, vertical or horizontal tabs, Scratchpad Notes, and JSON backup/restore.

---

## Install Dependencies

### Ubuntu / Debian / Linux Mint / Pop!_OS
```bash
sudo apt update
sudo apt install -y libgtk-3-0 libwebkit2gtk-4.1-0
# For building from source:
sudo apt install -y build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev
```

### Fedora
```bash
sudo dnf install -y gtk3 webkit2gtk4.1
# For building from source:
sudo dnf install -y gcc pkg-config gtk3-devel webkit2gtk4.1-devel
```

### Arch Linux / Manjaro
```bash
sudo pacman -S gtk3 webkit2gtk-4.1
```

---

## Quick Install (from Release Tarball)

1. Download **`AegisBrowser-v1.4-Linux-x86_64.tar.gz`** from the Releases page (built automatically via GitHub Actions).
2. Extract and run the installer:
```bash
tar -xzf AegisBrowser-v1.4-Linux-x86_64.tar.gz
./install-linux.sh
```
This installs `aegis-browser` to `~/.local/bin/`, registers the icon, and adds **Aegis Browser** to your desktop launcher.

To uninstall:
```bash
./uninstall-linux.sh
```

---

## Building from Source

```bash
# Run unit and security tests
cargo test

# Build optimized release binary
cargo build --release

# Package distributable tarball (dist/AegisBrowser-v1.4-Linux-x86_64.tar.gz)
./installer/package-linux.sh 1.4
```

---

## License

Released under the [MIT License](LICENSE).
