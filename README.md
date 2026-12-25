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
    <img src="https://img.shields.io/badge/License-All%20Rights%20Reserved-c93b46?style=flat-square" alt="All Rights Reserved" />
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
- **Instant deal verdict** — clearly distinguishes regular sales (`Good` 50%+ and `Excellent` 75%+ in Steam green), games matching their **Best Price** (Steam blue), and brand-new **New Record** all-time lows (gold).
- **Total control** — add games outside your Steam wishlist, favorite your top picks, filter, sort, export backups, open games directly in the Steam client, and get notified automatically when prices drop.
- **Truly native & lightweight** — GPU-accelerated desktop app built in **Rust + [GPUI](https://www.gpui.rs/)** (the UI framework behind Zed), with zero Electron overhead and zero API keys required.

---

## ✨ Features

- **Sign in with Steam (OpenID 2.0) or SteamID64** — Connect with one click through Steam's official login page (or paste your 17-digit `SteamID64`) to automatically sync games added or removed on Steam, with profile avatar and username display.
- **Track Games Outside Your Wishlist** — Search directly on the Steam Store (`+ Add Game`) to add or remove individual games anytime. Off-wishlist games get a subtle badge and automatically merge into your synced list if you later add them on Steam.
- **New Record vs. Best Price Detection** — Compares live Steam discounts against recorded historical lows via CheapShark in batched requests with automatic circuit-breaker protection, highlighting brand-new records in gold and matched all-time lows in Steam blue.
- **Fast 2-Phase Auto-Refresh** — Loads Steam prices and cached covers first, then fills historical lows in the background without blocking the UI. Configurable interval (`5m`, `10m`, `30m`, `1h`, or `Off`).
- **Native OS Integration** — Official macOS `UNUserNotificationCenter` notifications, `SMAppService` Launch at Login, optional **Hide Dock Icon when closed**, macOS Menu Bar & Windows System Tray background mode, and direct Steam client links (`steam://store/<appid>`).
- **Favorites, Instant Search, Filters & Sorting** — Search your list in real time, filter by `Favorites`, `On Sale`, `New Record`, `Best Price`, `Good` (50%+), `Excellent` (75%+), `Not on Wishlist`, or `Free`, and sort by order, name, price, discount, or best deals first.
- **Multi-Region & Multi-Language** — Switch between Brasil (BRL), United States (USD), España (EUR), United Kingdom (GBP), and 日本 (JPY) — both the UI language and Steam Store prices update automatically.
- **First-Run Quick Guide & Portable Backups** — Interactive onboarding guide on first launch (reopenable anytime via `?`), atomic local persistence, and one-click JSON Import/Export.

---

## 📦 Download & Install

Grab the latest prebuilt release for your platform from the [**Releases**](https://github.com/bradovik/steam-waitlist/releases/latest) page (see full release history in [CHANGELOG.md](CHANGELOG.md)):

| Platform | Architecture | Download |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (M1–M4) | `Waitlist-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel | `Waitlist-macos-x64.dmg` / `.zip` |
| **Windows** | x64 | `Waitlist-windows-x64.zip` |
| **Linux** | x64 | `Waitlist-linux-x64.tar.gz` |

> **macOS Gatekeeper note:** Because this is a free community release without a paid Apple Developer certificate, macOS may block the first launch (*"Apple could not verify..."*). After dragging `Waitlist.app` to `/Applications`, either open **System Settings → Privacy & Security → Open Anyway**, or run:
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

- **100% local & transparent** — Waitlist never sees your Steam password, cookies, or private credentials, and requires zero API keys. The source code is publicly auditable on GitHub.
- Only queries public endpoints: Steam OpenID 2.0 (identity verification only), Steam Store API, `IWishlistService/GetWishlist/v1` (public wishlists), CheapShark public API, and open exchange rates.
- All release binaries are compiled publicly via [GitHub Actions](.github/workflows/release.yml).

---

## 📄 License & Credits

Created by **[Bradovik](https://github.com/bradovik)** · **All Rights Reserved** ([LICENSE](LICENSE)).
Free for personal, non-commercial use. Copying, modifying, redistributing, or commercial use without prior written permission is prohibited.

<sub>Waitlist is an independent project and is not affiliated with Valve Corporation or Steam.</sub>
