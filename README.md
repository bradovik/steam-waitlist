<div align="center">

<p align="center">
  <img src="assets/logo_transparent.svg" alt="Waitlist Logo" width="76" height="76" valign="middle" />
  <br />
  <h1>Waitlist</h1>
</p>

<p align="center">
  <strong>Stop paying full price. Know if a Steam sale is actually worth it — across your entire wishlist at once.</strong>
</p>

<p align="center">
  <a href="https://github.com/bradovik/steam-waitlist/releases/latest">
    <img src="https://img.shields.io/github/v/release/bradovik/steam-waitlist?style=flat-square&color=1a9fff&label=Release" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI-66c0f4?style=flat-square&logo=rust" alt="Rust + GPUI" />
  <img src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows%20%7C%20Linux-4c6b22?style=flat-square" alt="Platforms" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-beee11?style=flat-square" alt="MIT License" />
  </a>
</p>

<p align="center">
  <img src="assets/preview.png" alt="Waitlist App Preview" width="100%" />
</p>

</div>

---

## 🎯 Why Waitlist?

Seeing a `-40%` badge on Steam feels tempting — until you realize the game was `-75%` a few months ago.

While there are great websites that let you check historical lows **one game at a time**, **Waitlist** brings the best of both worlds together: it **syncs directly with your Steam Wishlist** and checks **every game's current price against its recorded all-time low in bulk**, giving you full control in a fast, native desktop app.

- **No more checking games one by one** — inspect your entire Steam wishlist at a glance.
- **Instant deal verdict** — clearly distinguishes regular sales (Steam green), games matching their **Best Price** (Steam blue), and brand-new **New Record** all-time lows (gold).
- **Total control** — add games outside your Steam wishlist, favorite your top picks, filter, sort, export backups, and get notified automatically when prices drop.
- **Truly native & lightweight** — GPU-accelerated desktop app built in **Rust + [GPUI](https://www.gpui.rs/)** (the UI framework behind Zed), with zero Electron overhead and zero login required.

---

## ✨ Features

- **Automatic Steam Wishlist Sync (No API Key)** — Link your 17-digit `SteamID64` and Waitlist automatically syncs games added or removed on Steam on every refresh.
- **Track Games Outside Your Wishlist** — Search directly on the Steam Store to add or remove individual games anytime. Off-wishlist games get a subtle badge and are automatically promoted if you later add them on Steam.
- **All-Time Low Detection (`BEST PRICE`)** — Compares live Steam discounts against recorded historical lows via CheapShark so you know immediately when a deal is truly worth buying.
- **Fast Background Auto-Refresh** — Batches Steam `price_overview` requests (25 games per request) while preserving locally cached covers. Configurable interval (`5m`, `10m`, `30m`, `1h`, or `Off`).
- **Native Desktop Notifications** — Get alerted on **macOS, Windows, and Linux** whenever a game goes on sale or hits its all-time best price.
- **Menu Bar / System Tray & Background Mode** — Closing the window keeps Waitlist monitoring prices silently in the background. Reopen instantly from the macOS Dock, macOS Menu Bar, or Windows System Tray.
- **Favorites, Instant Search, Filters & Sorting** — Search your list in real time, filter by `Favorites`, `On Sale`, `Best Price`, `50%+ Off`, `Not on Wishlist`, or `Free`, and sort by order, name, price, or discount.
- **Multi-Region & Multi-Language** — Switch between Brasil (BRL), United States (USD), España (EUR), United Kingdom (GBP), and 日本 (JPY) — both the UI language and Steam Store prices update automatically.
- **Atomic Persistence & Portable Backups** — Saves progress safely to disk after every update and supports one-click JSON Import/Export.

---

## 📦 Download & Install

Grab the latest prebuilt release for your platform from the [**Releases**](https://github.com/bradovik/steam-waitlist/releases/latest) page:

| Platform | Architecture | Download |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (M1–M4) | `Waitlist-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel | `Waitlist-macos-x64.dmg` / `.zip` |
| **Windows** | x64 | `Waitlist-windows-x64.zip` |
| **Linux** | x64 | `Waitlist-linux-x64.tar.gz` |

> **macOS Gatekeeper note:** Because this is a free open-source release without a paid Apple Developer certificate, macOS may block the first launch (*"Apple could not verify..."*). After dragging `Waitlist.app` to `/Applications`, either open **System Settings → Privacy & Security → Open Anyway**, or run:
> ```bash
> xattr -cr /Applications/Waitlist.app
> ```

---

## 🛠️ Building from Source

Make sure you have the [Rust toolchain](https://rustup.rs) installed:

```bash
git clone https://github.com/bradovik/steam-waitlist.git
cd steam-waitlist
cargo run --release
```

### 🍎 Packaging a native macOS `.app` / `.dmg`

```bash
cargo install cargo-bundle
cargo bundle --release
```

Generated bundles are placed in `target/release/bundle/osx/Waitlist.app` and `target/release/bundle/dmg/Waitlist.dmg`.

### 🐧 Linux Build Dependencies (Ubuntu/Debian)

```bash
sudo apt-get install -y \
  libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libvulkan-dev libfontconfig1-dev libssl-dev pkg-config
```

---

## 🔒 Privacy & Transparency

- **100% local & open source** — Waitlist never asks for your Steam login, password, cookies, or API keys.
- Only queries public endpoints: Steam Store API, `IWishlistService/GetWishlist/v1` (public wishlists), CheapShark public API, and open exchange rates.
- All release binaries are compiled publicly via [GitHub Actions](.github/workflows/release.yml).

---

## 📄 License & Credits

Created by **[Bradovik](https://github.com/bradovik)** · Released under the [MIT License](LICENSE).

<sub>Waitlist is an independent open-source project and is not affiliated with Valve Corporation or Steam.</sub>
