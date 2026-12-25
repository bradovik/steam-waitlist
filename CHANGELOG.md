# Changelog

All notable changes to **Waitlist** are documented in this file.

## [v0.2.0] - 2026-12-25

### Added
- **Dedicated Shopping Cart & Sale Planner Page:** compact 1-game-per-row Steam-style table with Full value, To pay, Total savings, budget status, purchase verdicts (`BUY` / `GOOD` / `WAIT`), cheaper official store buttons, 1:1 Steam launch icons, ping-pong marquee titles, and click-to-strike rows to mark purchased games.
- **Game Details Popup with Interactive Price History Chart:** clicking any game card opens a Steam-native popup featuring an interactive SteamDB-style step-line price chart (hover for exact date, price, and discount), purchase verdict explanation, all-time low, and official store comparison.
- **Official Store Price Comparison:** automatically displays authorized external store deals (Nuuvem, Fanatical, GreenManGaming, Humble Store, GOG, Epic, Gamesplanet, etc.) when at least 5% cheaper than Steam — with zero extra API calls.
- **Budget Filter with Automatic Currency Formatting:** filter your wishlist by maximum budget using an ATM-style currency mask adapted to the active currency.
- **Independent Language & Currency Selectors:** choose UI language (`PT`, `EN`, `ES`, `JA`) independently from Steam Store currency (`BRL`, `USD`, `EUR`, `GBP`, `JPY`).
- **Automatic Update Checker:** checks GitHub Releases on startup with an optional update popup and a saved "Update now" button in Settings.
- **Silent Startup on OS Login:** automatically starts minimized to the Menu Bar / System Tray when launched at login, respecting macOS Hide Dock Icon.
- **Visible Draggable Vertical Scrollbar** and **Steam-standard Minimum Window Size (`900×620`)**.

### Changed
- Converted **Settings** from a modal into a dedicated in-app page and moved **Import / Export JSON Backup** from the header into **Settings -> Data**.
- Integrated the auto-refresh interval selector directly into the **Refresh** split button (`[ REFRESH | 5m ]`).
- Refined the entire UI to match Steam's authentic sharp-cornered flat design, status-colored price blocks (gold for New Record, blue for Best Price, green for regular sales), larger borderless card action buttons (`28×28`), crisp vector search icon, and streamlined header counter.
- Fixed clicking outside text inputs to properly blur focus.

---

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
