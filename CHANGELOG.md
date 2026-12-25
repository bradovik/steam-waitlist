# Changelog

All notable changes to **Waitlist** are documented in this file.

## [v0.1.4] - 2026-12-25

### Added
- **First-Run Welcome & Quick Guide Modal** explaining card colors, tags (`New Record`, `Best Price`, `Good`, `Excellent`, `Not on Wishlist`), Steam sync, manual game additions, favorites, and card click behavior (reopenable anytime via the `?` button in the header).
- **Hide Dock Icon on Close** toggle in Settings for macOS using Apple's official `NSApplicationActivationPolicy`, keeping Waitlist active in the Menu Bar when the window is closed.
- **Good (50%+) & Excellent (75%+) Discount Tiers** added as clean card tags, filter options, and notification modes.
- **Solid Vector Icons** for `NEW RECORD` (flame) and `BEST PRICE` (dollar sign) matching Steam's native UI style.

### Changed
- **2-Step Manual Game Addition:** adding individual games now loads Steam details and covers immediately in Step 1, then fetches historical lows asynchronously in Step 2 with a per-card shimmer placeholder.
- Moved **Clear Waitlist** out of the header into **Settings -> Data** with a dedicated card and confirmation modal.

---

## [v0.1.3] - 2026-12-25

### Added
- **New Record vs. Best Price Differentiation:** games that beat their previous historical max discount or set a new record within the last 14 days are highlighted in gold (`NEW RECORD`), while games matching an older all-time low stay in Steam blue (`BEST PRICE`).
- Added **New Record** filter option, header counter, and priority sorting in *Best Price First*.

---

## [v0.1.2] - 2026-12-25

### Added
- **Open Games in Steam Client by Default:** clicking any game card now opens the store page directly in the Steam desktop client (`steam://store/<appid>`).
- Added **Open game pages in** setting (*Steam Client* / *Web Browser*) under **Settings -> System**.

---

## [v0.1.1] - 2026-12-25

### Added
- **Sign in with Steam (OpenID 2.0):** one-click browser authentication via local callback (zero API keys, zero passwords) with automatic Steam avatar and username display via `miniprofile` (falling back cleanly to a `U` badge and localized default name if unavailable).
- **Native Apple macOS APIs:** migrated macOS notifications to `UNUserNotificationCenter` (with foreground banner support) and Launch at Login to `SMAppService.mainAppService`.
- **Batched CheapShark API + Circuit Breaker + 24h Cooldown:** decoupled Steam loading (Phase 1) from CheapShark historical lows (Phase 2), batching up to 20 games per request, preserving cached data across unlink/re-link, and showing a clear dismissible banner if CheapShark temporarily rate-limits.
- **Spotify-Style Marquee Text:** overflowing game titles and historical low strings smoothly scroll back and forth with edge fade shadows.
- **macOS `Cmd+Q` & Native Menu Bar Quit** (`Ctrl+Q` on Windows/Linux).
- **Ad-hoc macOS Code Signing & Applications Symlink** in generated `.dmg` releases.

### Changed
- Rebuilt **Steam Account Modal** (3 clean states: Unlinked, Connected Overview with unlink confirmation, and Linking Loading Screen), **Settings -> Notifications** (uniform toggle + radio grid), and the **Sync Progress & Rate-Limit Banner**.
- Added scroll support to all modals for smaller screens.

---

## [v0.1.0] - 2026-12-24

### Added
- Initial open-source release of **Waitlist** built with Rust + GPUI for macOS (Apple Silicon & Intel), Windows (x64), and Linux (x64).
- Steam Wishlist sync via 17-digit `SteamID64`, manual game search/addition directly from Steam Store, CheapShark historical low tracking, favorites, multi-language/multi-currency support (`BRL`, `USD`, `EUR`, `GBP`, `JPY`), auto-refresh, system tray/menu bar background mode, and portable JSON import/export.
