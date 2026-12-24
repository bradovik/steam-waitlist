# Waitlist

**Stop paying full price.** A fast, native, GPU-accelerated Steam wishlist & price drop tracker built in **Rust** with **GPUI**.

No login, no Steam API key, no Electron bloat — just a lightweight native desktop app for **macOS (Apple Silicon & Intel)**, **Windows**, and **Linux**.

---

## Features

- **Steam-Native Look & Performance**: GPU-rendered desktop UI built with [GPUI](https://www.gpui.rs/) (the UI framework powering Zed), with responsive 1–2 column grid layout and smooth skeleton shimmer animations.
- **Sync Your Steam Account (No API Key Required)**: Link your 17-digit `SteamID64` to automatically sync additions and removals from your public Steam wishlist.
- **Add & Track Games Independently**: Search directly on the Steam Store to add or remove individual games at any time. Games not in your synced Steam wishlist are clearly tagged (`NOT ON WISHLIST`) and automatically promoted if you add them on Steam later.
- **Fast Background Auto-Refresh**: Batches Steam `price_overview` requests (25 games per request) while preserving locally cached covers and metadata. Configurable interval (`5m`, `10m`, `30m`, `1h`, or `Off`).
- **Historical Low Detection**: Tracks all-time low discounts via CheapShark and highlights games currently matching or beating their recorded best price (`★ BEST PRICE`).
- **Native Desktop Notifications**: Get notified automatically when games go on sale or hit their all-time best price (macOS, Windows, and Linux).
- **Menu Bar / System Tray & Background Mode**: Closing the window keeps Waitlist running quietly in the background (reopen anytime from the macOS Dock, macOS Menu Bar, or Windows System Tray).
- **Favorites, Instant Search, Filters & Sorting**: Filter by `All`, `Favorites`, `On Sale`, `Best Price`, `50%+ Off`, `Not on Wishlist`, or `Free`, and sort by order, name, price, or discount.
- **Multi-Region & Multi-Language**: Switch between 🇧🇷 Brasil (`BRL`), 🇺🇸 United States (`USD`), 🇪🇸 España (`EUR`), 🇬🇧 United Kingdom (`GBP`), and 🇯🇵 日本 (`JPY`) — UI language and Steam Store prices update automatically.
- **Portable JSON Import / Export & Atomic Persistence**: Every progress step is saved atomically to disk, and you can export/import portable JSON backups anytime.

---

## Installation

Download the latest prebuilt binary for your platform from the **GitHub Releases** tab:

- **macOS (Apple Silicon / M1–M4)**: `Waitlist-macos-arm64.dmg`
- **macOS (Intel)**: `Waitlist-macos-x64.dmg`
- **Windows (x64)**: `Waitlist-windows-x64.zip`
- **Linux (x64)**: `Waitlist-linux-x64.tar.gz`

> **macOS Gatekeeper note:** Because this is a free open-source build without a paid Apple Developer certificate, macOS may show an *"unidentified developer"* warning on first launch. To open it, run:
> ```bash
> xattr -cr /Applications/Waitlist.app
> ```

---

## Building from Source

Make sure you have the [Rust toolchain](https://rustup.rs) installed.

```bash
git clone https://github.com/bradovik/waitlist.git
cd waitlist
cargo run --release
```

### Creating a native macOS `.app` / `.dmg` bundle

```bash
cargo install cargo-bundle
cargo bundle --release
```

The generated bundles will be in `target/release/bundle/osx/Waitlist.app` and `target/release/bundle/dmg/Waitlist.dmg`.

### Linux system dependencies

On Ubuntu/Debian, install the standard GPUI build libraries:

```bash
sudo apt-get install -y libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libvulkan-dev libfontconfig1-dev libssl-dev pkg-config
```

---

## Privacy & Open Source

- **100% local**: Waitlist never asks for your Steam password, cookies, or API keys.
- Only queries public endpoints: Steam Store API, `IWishlistService/GetWishlist/v1` (public wishlists), CheapShark public API, and open exchange rates.
- Created by **[Bradovik](https://github.com/bradovik)** · Licensed under the [MIT License](LICENSE).

*Waitlist is an independent open-source project and is not affiliated with Valve Corporation or Steam.*
