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
  <img src="assets/preview.png" alt="Waitlist Main View" width="100%" />
</p>

</div>

---

## 🎯 Why Waitlist?

Seeing a `-40%` badge on Steam feels tempting — until you realize the game was `-75%` a few months ago.

While there are great websites that let you check historical lows **one game at a time**, **Waitlist** brings everything together in a fast, native desktop app: it **syncs directly with your Steam Wishlist**, checks **every game's current price against its all-time low in bulk**, compares **authorized official stores**, lets you inspect **interactive price history charts**, and helps you **plan your Steam Sale shopping cart** down to the exact cent.

- **No more checking games one by one** — inspect your entire Steam wishlist at a glance.
- **Instant deal verdict** — clearly distinguishes regular sales (Steam green), games matching their **Best Price** (Steam blue), and brand-new **New Record** all-time lows (gold).
- **Plan your Steam Sale budget** — filter games that fit your wallet, build a shopping cart with full value, amount to pay, and total savings, and check off games as you buy them.
- **Truly native & lightweight** — GPU-accelerated desktop app built in **Rust + [GPUI](https://www.gpui.rs/)** (the UI framework behind Zed), with zero Electron overhead and zero API keys required.

---

## 🛒 Shopping Cart & Sale Planner

Select the games you want to buy during a Steam Sale to view a compact Steam-style table with **Full value**, **To pay**, **Total savings**, **Buy / Good / Wait** purchase verdicts, cheaper official store links, direct **Steam** launch buttons, and click-to-strike rows to check off purchased games.

<p align="center">
  <img src="assets/preview-cart.png" alt="Waitlist Shopping Cart & Sale Planner" width="100%" />
</p>

---

## ✨ Features

- **Sign in with Steam (OpenID 2.0) or SteamID64** — Connect with one click through Steam's official login page (or paste your 17-digit `SteamID64`) to automatically sync games added or removed on Steam, with profile avatar and username display.
- **Interactive Price History Chart & Game Details Popup** — Click any game card to inspect its interactive SteamDB-style step-line price chart (hover for exact date, price, and discount), purchase verdict (`BUY` / `GOOD` / `WAIT`), all-time low, and official store comparison.
- **Shopping Cart & Budget Filter** — Filter your wishlist by maximum budget with automatic currency formatting, then add games to the dedicated Shopping Cart page to compare full value, amount to pay, savings, and verdicts side by side.
- **Official Store Price Comparison** — Automatically surfaces authorized external stores (Nuuvem, Fanatical, GreenManGaming, Humble Store, GOG, Gamesplanet, and more) whenever a game is at least 5% cheaper than on Steam — with zero extra API calls.
- **New Record vs. Best Price Detection** — Compares live Steam discounts against recorded historical lows via CheapShark in batched requests with automatic circuit-breaker protection, highlighting brand-new records in gold and matched all-time lows in Steam blue.
- **Track Games Outside Your Wishlist** — Search directly on the Steam Store (`+ Add Game`) to add or remove individual games anytime. Off-wishlist games get a subtle badge and automatically merge into your synced list if you later add them on Steam.
- **Independent Language & Currency** — Switch interface language (`PT`, `EN`, `ES`, `JA`) independently from your Steam Store currency (`BRL`, `USD`, `EUR`, `GBP`, `JPY`).
- **Native OS Integration & Auto-Updates** — Official macOS `UNUserNotificationCenter` notifications, `SMAppService` silent Launch at Login, optional **Hide Dock Icon when closed**, macOS Menu Bar & Windows System Tray background mode, direct Steam client links (`steam://store/<appid>`), dedicated Settings page, portable JSON backup Import/Export, and automatic GitHub release update checks.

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
