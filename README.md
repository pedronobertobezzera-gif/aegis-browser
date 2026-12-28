<div align="center">
  <img src="assets/aegis_logo.png" alt="Aegis Browser Logo" width="112" height="112" />
  <h1>Aegis Browser</h1>
  <p><strong>Ultra-lightweight native browser for Windows, Linux &amp; Android.</strong></p>
  <p>
    Built-in AdBlock, YouTube SponsorBlock, Encrypted Password Vault, Split View, 6 UI languages, and fast downloads — packed into a tiny native app.
  </p>

  <p>
    <a href="https://github.com/pedronobertobezzera-gif/aegis-browser/releases/latest">
      <img src="https://img.shields.io/badge/release-v1.4.1-10b981?style=flat-square" alt="Release v1.4.1" />
    </a>
    <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Kotlin-f97316?style=flat-square" alt="Built with Rust and Kotlin" />
    <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20Android-0ea5e9?style=flat-square" alt="Windows, Linux and Android" />
    <img src="https://img.shields.io/badge/languages-6-3f3f46?style=flat-square" alt="6 Languages" />
    <img src="https://img.shields.io/badge/license-MIT-6366f1?style=flat-square" alt="MIT License" />
  </p>

  <p>
    <a href="https://pedronobertobezzera-gif.github.io/aegis-browser/"><strong>Official Website</strong></a> •
    <a href="#download--installation">Download</a> •
    <a href="#benchmarks">Benchmarks</a> •
    <a href="#features">Features</a> •
    <a href="#security">Security</a> •
    <a href="#building-from-source">Build from Source</a>
  </p>

  <p>
    <a href="https://github.com/pedronobertobezzera-gif/aegis-browser/releases/download/v1.4.1/AegisBrowser-WindowsSetup-v1.4.1.exe">
      <img src="https://img.shields.io/badge/Download-Windows%20Setup%20(3.6%20MB)-10b981?style=for-the-badge" alt="Download Windows Setup" />
    </a>
    <a href="https://github.com/pedronobertobezzera-gif/aegis-browser/releases/download/v1.4.1/AegisBrowser-v1.4.1-Linux-x86_64.tar.gz">
      <img src="https://img.shields.io/badge/Download-Linux%20(1.54%20MB)-27272a?style=for-the-badge" alt="Download Linux" />
    </a>
    <a href="https://github.com/pedronobertobezzera-gif/aegis-browser/releases/download/v1.4.1/AegisBrowser-v1.4.1-Android.apk">
      <img src="https://img.shields.io/badge/Download-Android%20APK%20(1.55%20MB)-27272a?style=for-the-badge" alt="Download Android APK" />
    </a>
  </p>
</div>

---

## Why Aegis Browser?

Modern browsers ship hundreds of megabytes of duplicated binaries, background updaters, bloatware feeds, and telemetry. **Aegis Browser** takes a different approach:

- **Tiny footprint**: a single native Rust executable (`2.77 MB` core binary, `1.54 MB` portable ZIP, `3.6 MB` native Windows Setup installer) powered by the WebView2 engine already installed in Windows 10/11 — plus dedicated native builds for **Linux** (GTK3 + WebKitGTK 4.1) and **Android** (Kotlin + Android WebView).
- **Zero bloat**: no crypto wallets, no news feeds, no background services, no account lock-in.
- **Real everyday features**: everything power users actually install extensions for — AdBlock, SponsorBlock, Split View, per-tab volume boost, dark mode for any site, multi-language translation, and an encrypted password vault — engineered natively in Rust with minimal RAM overhead.

- **6 Built-in UI Languages**: switch the entire browser interface live (no restart needed) between **English**, **Português (Brasil)**, **Español**, **Français**, **Deutsch**, and **日本語** — right from Settings or on first launch.

---

## Benchmarks

Measured locally on Windows 11 (x64) under comparable idle/browsing sessions:

| Metric | Aegis Browser v1.4 | Brave | Microsoft Edge |
| :--- | :---: | :---: | :---: |
| **Disk Footprint** | **2.77 MB** (`1.54 MB` ZIP / `3.6 MB` Setup) | ~1,113 MB | ~1,169 MB |
| **Active Processes** | **7** | 14 | — |
| **Private RAM** | **~214 MB** | ~878 MB | — |
| **Total Working Set** | **~340–357 MB** | ~1,380 MB | — |
| **Warm Window Launch** | **~68 ms** | ~385 ms | — |

*Numbers reflect real measurements on a single Windows 11 test machine and will vary depending on open websites and hardware.*

---

## Features

### Performance & Memory
- **Lazy Session Restore**: restored background tabs consume `0 MB` until you click them.
- **Automatic Tab Suspension**: inactive background tabs without audio are automatically suspended via native `TrySuspend`.
- **8-Connection Download Accelerator**: segmented `HTTP Range` downloads with smoothed speed reporting, pause/resume, persistent history, risk warnings, and an optional *"Download anyway"* override.

### Privacy & Ad Blocking
- **Built-in AdBlock Engine**: blocks ad/tracker sub-resources in Rust before they load, with CSS cosmetic filtering, 1-click remote filter list updates, per-site allowlist, and custom domain rules.
- **YouTube SponsorBlock**: automatically skips sponsored segments on `youtube.com/watch` with zero overhead on other sites.
- **Anti-Cookie Banners & URL Cleaning**: hides intrusive cookie popups via lightweight CSS and automatically strips tracking query parameters (`utm_*`, `fbclid`, `gclid`, etc.).
- **Clean Browser Identity**: strips Microsoft Edge branding from `User-Agent`, `Sec-CH-UA` Client Hints, `navigator.userAgentData`, error pages, password popups, JavaScript dialogs (`alert`/`confirm`/`prompt`/`beforeunload`), and right-click context menus.
- **True Incognito Tabs**: isolated in-memory WebView2 `InPrivate` sessions.

### Productivity & Quality of Life
- **Split View & Link Peek**: view two websites side-by-side (swap or close in 1 click) or `Shift + Click` any link to preview it alongside your current tab.
- **Workspaces**: organize tabs into separate spaces (*Personal*, *Work*, *Study*, or custom workspaces).
- **Command Palette (`Ctrl+K`)**: quick-switch tabs, run browser commands, adjust per-tab volume, or search instantly.
- **Per-Tab Audio Control (`0%–200%`)**: mute or boost volume individually per tab from the tab context menu or Command Palette.
- **1-Click Picture-in-Picture**: pop out videos from any site into a floating window.
- **14-Language Page Translator**: translate full web pages on demand and toggle back to the original text anytime.
- **Per-Site Dark Mode**: toggle dark mode on any website while preserving real photo and video colors.
- **Clipboard Screenshots**: capture the current page directly to the Windows clipboard (`Ctrl+V`) without leaving temporary files on disk.
- **DPAPI Password Vault**: encrypted local password manager with 1-click autofill, editable save prompt, and CSV import from Chrome, Edge, Brave, and Firefox.
- **Flexible Layout**: horizontal or vertical sidebar tabs, optional Bookmarks Bar (`Ctrl+Shift+B`), multi-window support (`Ctrl+N`), scratchpad notes, first-run browser importer, JSON backup/restore, and lightweight GitHub Releases auto-updater.

---

## Security

Aegis Browser applies defense-in-depth hardening without adding background processes or runtime bloat:

- **Windows DPAPI Encryption**: saved passwords are encrypted at rest with `CryptProtectData` tied to the current Windows user account — never stored in plaintext.
- **Per-Tab Cryptographic IPC Nonces**: each tab gets a unique 128-bit nonce so untrusted web pages cannot spoof internal browser messages, credential prompts, or translation requests.
- **Backend-Verified Credential Origins**: password save prompts always bind to the Rust-verified tab URL, preventing cross-domain phishing.
- **Strict UI CSP & Hardened WebViews**: Content Security Policy on the privileged UI shell, `AreHostObjectsAllowed(false)`, DevTools disabled on the UI shell in release builds, and dangerous URI scheme blocking (`javascript:`, `ms-msdt:`, `search-ms:`, etc.).
- **Safe Native OS Calls**: uses Win32 `ShellExecuteW` instead of shell spawning (`cmd /C`), blocks SSRF/HTTP downgrades in the updater, and verifies executable integrity with Windows CNG SHA-256 (`bcrypt.dll`).
- **SmartScreen & Clear Browsing Data**: keeps native SmartScreen protection active and provides native time-range data clearing (`Ctrl+Shift+Delete`).

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + T` / `Ctrl + W` | New tab / Close current tab |
| `Ctrl + Shift + T` | Reopen last closed tab |
| `Ctrl + Shift + N` | New Incognito tab |
| `Ctrl + N` | New window |
| `Ctrl + K` | Open Command Palette |
| `Ctrl + L` / `F6` | Focus address bar |
| `Ctrl + Shift + B` | Toggle Bookmarks Bar |
| `Ctrl + F` | Find in page |
| `Ctrl + J` / `Ctrl + H` | Downloads / History |
| `Ctrl + P` | Print page |
| `Ctrl + Shift + Delete` | Clear browsing data |
| `Ctrl + 1–9` / `Ctrl + Tab` | Switch tabs |
| `Alt + ←` / `Alt + →` | Back / Forward |
| `Shift + Click` | Open link in Split View (Link Peek) |

---

## Download & Installation

### Windows (Recommended Installer)
1. Download [**`AegisBrowser-WindowsSetup-v1.4.1.exe`**](https://github.com/pedronobertobezzera-gif/aegis-browser/releases/download/v1.4.1/AegisBrowser-WindowsSetup-v1.4.1.exe) (`3.6 MB`) from the [Latest Release](https://github.com/pedronobertobezzera-gif/aegis-browser/releases/latest) page.
2. Double-click it and click **Install** — no admin privileges required. It adds Start Menu and Desktop shortcuts, registers Aegis in Windows Default Apps, and includes a clean native uninstaller in **Installed Apps**.

> **Note about Windows SmartScreen:** Because Aegis is an independent open-source project without a paid EV code-signing certificate, Windows SmartScreen may show *"Windows protected your PC"* on first launch. Click **More info** → **Run anyway**, or audit and compile the full source code yourself below.

### Windows Portable ZIP (Optional)
Download **`AegisBrowser-v1.4.1-Windows-x64.zip`**, extract it, and run **`aegis-browser.exe`** directly without installing.

### Linux (x86_64 · Wayland & X11)
1. Download **`AegisBrowser-v1.4.1-Linux-x86_64.tar.gz`** from the [Latest Release](https://github.com/pedronobertobezzera-gif/aegis-browser/releases/latest) page.
2. Make sure GTK3 and WebKitGTK 4.1 are installed (`sudo apt install libgtk-3-0 libwebkit2gtk-4.1-0` on Ubuntu/Debian, `sudo dnf install gtk3 webkit2gtk4.1` on Fedora, or `sudo pacman -S gtk3 webkit2gtk-4.1` on Arch).
3. Extract and install:
```bash
tar -xzf AegisBrowser-v1.4.1-Linux-x86_64.tar.gz
./install-linux.sh
```
See [`linux/README.md`](linux/README.md) for Linux build instructions.

### Android (7.0+)
1. Download **`AegisBrowser-v1.4.1-Android.apk`** from the [Latest Release](https://github.com/pedronobertobezzera-gif/aegis-browser/releases/latest) page.
2. Tap the `.apk` file on your Android phone (allow *"Install unknown apps"* if prompted) and launch **Aegis Browser**.
See [`android/README.md`](android/README.md) for Android build instructions.

**Windows Requirements:** Windows 10 or Windows 11 (64-bit) with Microsoft WebView2 Runtime (pre-installed on Windows 11 and updated Windows 10 systems).

---

## Building from Source

### Prerequisites
- [Rust toolchain](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- Visual Studio 2022 Build Tools with **Desktop development with C++** and Windows 10/11 SDK

### Build & Test

```powershell
# Run unit and security tests
cargo test

# Build optimized release binary (target\release\aegis-browser.exe)
.\build-release.ps1

# Package distributable ZIP (dist\AegisBrowser-v1.4-Windows-x64.zip)
powershell -ExecutionPolicy Bypass -File .\installer\empacotar-release.ps1
```

---

## Project Structure

```text
aegis-browser/
├── assets/          # App icon (.ico), logo PNGs, and Windows resource file
├── docs/            # Static landing page for GitHub Pages (EN / PT-BR)
├── installer/       # Native Windows Setup wizard (setup-app), scripts, and release packager
├── linux/           # Native Linux edition (Rust + GTK3 + WebKitGTK 4.1)
├── android/         # Native Android edition (Kotlin + Android WebView + Keystore AES-256-GCM)
├── src/
│   ├── main.rs      # Entry point, single-window / multi-window bootstrap, Win32 event loop
│   ├── browser.rs   # Tab lifecycle, WebView2 integration, native dialogs, Split View, clipboard
│   ├── adblock.rs   # AdBlock engine, cosmetic CSS, SponsorBlock, page scripts
│   ├── downloader.rs# Multi-connection HTTP Range download manager & risk checks
│   ├── security.rs  # URL/scheme validation, rate limiter, Windows CNG SHA-256, security log
│   ├── storage.rs   # Settings, bookmarks, history, workspaces, DPAPI password vault, backups
│   ├── importer.rs  # Import bookmarks/history from Chrome, Edge, Brave, Firefox, and HTML
│   └── updater.rs   # HTTPS/anti-SSRF GitHub Releases updater & batch page translator
└── ui/              # Lightweight zero-framework HTML/CSS/JS browser shell (6 languages)
```

---

## License

Released under the [MIT License](LICENSE).
