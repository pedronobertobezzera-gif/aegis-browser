<div align="center">
  <img src="assets/aegis_logo.png" alt="Aegis Browser Logo" width="112" height="112" />
  <h1>Aegis Browser — Android Edition</h1>
  <p><strong>Ultra-lightweight native Android browser built in Kotlin + Android WebView.</strong></p>
  <p>
    Thumb-friendly bottom navigation, built-in AdBlock, YouTube SponsorBlock, Hardware-backed AES-256-GCM Password Vault, 6 UI languages, and 14-language page translation — in a tiny ~2–3 MB APK.
  </p>

  <p>
    <img src="https://img.shields.io/badge/release-v1.4.0-10b981?style=flat-square" alt="Release v1.4.0" />
    <img src="https://img.shields.io/badge/built%20with-Kotlin-7f52ff?style=flat-square" alt="Built with Kotlin" />
    <img src="https://img.shields.io/badge/platform-Android%207.0%2B-3ddc84?style=flat-square" alt="Android 7.0+" />
    <img src="https://img.shields.io/badge/languages-6-3f3f46?style=flat-square" alt="6 Languages" />
    <img src="https://img.shields.io/badge/license-MIT-6366f1?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## Features

- **Ultra-Lightweight APK (~2–3 MB)**: zero bundled Chromium/Flutter bloat — uses Android's native system WebView.
- **One-Handed Bottom Bar**: address bar, HTTPS indicator, live AdBlock counter badge, tabs switcher, and navigation placed cleanly at thumb reach.
- **Built-in AdBlock & Privacy**: blocks ad/tracker sub-resources before they load (saving mobile data & battery), hides cookie banners, strips URL tracking parameters (`utm_*`, `fbclid`, `gclid`), and supports **YouTube SponsorBlock**.
- **Hardware-Backed Password Vault**: encrypts saved passwords with **Android Keystore (`AES-256-GCM`)**, with 1-click autofill.
- **6 Built-in UI Languages**: instant live switching between **English**, **Português (Brasil)**, **Español**, **Français**, **Deutsch**, and **日本語**.
- **Everyday Power Tools**: Incognito tabs, per-site Dark Mode, Desktop Site mode, 14-language Page Translator, Pull-to-Refresh, Fullscreen Video, Find in Page, Scratchpad Notes, Custom Error Page, Blocked-Site Warning (*"Enter anyway"*), and Download Risk Warnings (*"Download anyway"*).
- **Android Default Browser Ready**: registers for `http://` and `https://` intents so you can set Aegis as your default phone browser.

---

## Install on Android

1. Download **`AegisBrowser-v1.4.0-Android.apk`** from the **Releases** or **Actions** tab.
2. Tap the `.apk` file on your Android phone (allow *"Install unknown apps"* if prompted).
3. Launch **Aegis Browser**!

---

## Building from Source

```bash
# Run unit tests
gradle testDebugUnitTest

# Build release APK
gradle assembleRelease
```

The signed APK is generated at `app/build/outputs/apk/release/app-release.apk`.

---

## License

Released under the [MIT License](LICENSE).
