<div align="center">
  <img src="assets/aegis_logo.png" alt="Aegis Browser Logo" width="112" height="112" />
  <h1>Aegis Browser</h1>
  <p><strong>Ultra-lightweight native Windows browser built in Rust.</strong></p>
  <p>
    Built-in AdBlock, YouTube SponsorBlock, DPAPI Password Vault, Split View, and 8-connection downloads — packed into a single <strong>2.77 MB</strong> executable.
  </p>

  <p>
    <a href="https://github.com/pedronobertobezzera-gif/aegis-browser/releases/latest">
      <img src="https://img.shields.io/badge/release-v1.4.0-10b981?style=flat-square" alt="Release v1.4.0" />
    </a>
    <img src="https://img.shields.io/badge/built%20with-Rust-f97316?style=flat-square" alt="Built with Rust" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0ea5e9?style=flat-square" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/binary-2.77%20MB-3f3f46?style=flat-square" alt="Binary Size 2.77 MB" />
    <img src="https://img.shields.io/badge/license-MIT-6366f1?style=flat-square" alt="MIT License" />
  </p>

  <p>
    <a href="#download--installation">Download</a> •
    <a href="#benchmarks">Benchmarks</a> •
    <a href="#features">Features</a> •
    <a href="#security">Security</a> •
    <a href="#building-from-source">Build from Source</a>
  </p>
</div>

---

## Why Aegis Browser?

Modern browsers ship hundreds of megabytes of duplicated binaries, background updaters, bloatware feeds, and telemetry. **Aegis Browser** takes a different approach:

- **Tiny footprint**: a single native Rust executable (`2.77 MB`, `1.51 MB` zipped) powered by the WebView2 engine already installed in Windows 10/11.
- **Zero bloat**: no crypto wallets, no news feeds, no background services, no account lock-in.
- **Real everyday features**: everything power users actually install extensions for — AdBlock, SponsorBlock, Split View, per-tab volume boost, dark mode for any site, multi-language translation, and an encrypted password vault — engineered natively in Rust with minimal RAM overhead.

- **6 Built-in UI Languages**: switch the entire browser interface live (no restart needed) between **English**, **Português (Brasil)**, **Español**, **Français**, **Deutsch**, and **日本語** — right from Settings or on first launch.

---

## Benchmarks

Measured locally on Windows 11 (x64) under comparable idle/browsing sessions:

| Metric | Aegis Browser v1.4 | Brave | Microsoft Edge |
| :--- | :---: | :---: | :---: |
| **Disk Footprint** | **2.77 MB** (`1.51 MB` ZIP) | ~1,113 MB | ~1,169 MB |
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
- **Clean Browser Identity**: strips Microsoft Edge branding from `User-Agent`, `Sec-CH-UA` Client Hints, `navigator.userAgentData`, error pages, password popups, and right-click context menus.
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

1. Go to the [Latest Release](https://github.com/pedronobertobezzera-gif/aegis-browser/releases/latest) page and download **`AegisBrowser-v1.4-Windows-x64.zip`** (`~1.5 MB`).
2. Extract the ZIP folder.
3. Run **`Instalar-Aegis.bat`** to install Aegis Browser (Start Menu, Desktop shortcut, and optional Default Browser registration in Windows) — or run **`aegis-browser.exe`** directly as a portable app.

**Requirements:** Windows 10 or Windows 11 (64-bit) with Microsoft WebView2 Runtime (pre-installed on Windows 11 and updated Windows 10 systems).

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
├── installer/       # Local installer, uninstaller, and release ZIP packager
├── src/
│   ├── main.rs      # Entry point, single-window / multi-window bootstrap, Win32 event loop
│   ├── browser.rs   # Tab lifecycle, WebView2 integration, IPC handlers, Split View, clipboard
│   ├── adblock.rs   # AdBlock engine, cosmetic CSS, SponsorBlock, page scripts
│   ├── downloader.rs# Multi-connection HTTP Range download manager & risk checks
│   ├── security.rs  # URL/scheme validation, rate limiter, Windows CNG SHA-256, security log
│   ├── storage.rs   # Settings, bookmarks, history, workspaces, DPAPI password vault, backups
│   ├── importer.rs  # Import bookmarks/history from Chrome, Edge, Brave, Firefox, and HTML
│   └── updater.rs   # HTTPS/anti-SSRF GitHub Releases updater & batch page translator
└── ui/              # Lightweight zero-framework HTML/CSS/JS browser shell
```

---

## License

Released under the [MIT License](LICENSE).
