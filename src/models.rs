use chrono::{DateTime, Local, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppLanguage {
    PtBr,
    EnUs,
    EsEs,
    EnGb,
    JaJp,
}

impl Default for AppLanguage {
    fn default() -> Self {
        Self::PtBr
    }
}

impl AppLanguage {
    pub const ALL: [AppLanguage; 5] = [
        AppLanguage::PtBr,
        AppLanguage::EnUs,
        AppLanguage::EsEs,
        AppLanguage::EnGb,
        AppLanguage::JaJp,
    ];

    pub fn flag(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "🇧🇷",
            AppLanguage::EnUs => "🇺🇸",
            AppLanguage::EsEs => "🇪🇸",
            AppLanguage::EnGb => "🇬🇧",
            AppLanguage::JaJp => "🇯🇵",
        }
    }

    pub fn country_label(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "Brasil",
            AppLanguage::EnUs => "United States",
            AppLanguage::EsEs => "España",
            AppLanguage::EnGb => "United Kingdom",
            AppLanguage::JaJp => "日本",
        }
    }

    pub fn short_code(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "BR",
            AppLanguage::EnUs => "US",
            AppLanguage::EsEs => "ES",
            AppLanguage::EnGb => "UK",
            AppLanguage::JaJp => "JP",
        }
    }

    pub fn steam_cc(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "br",
            AppLanguage::EnUs => "us",
            AppLanguage::EsEs => "es",
            AppLanguage::EnGb => "gb",
            AppLanguage::JaJp => "jp",
        }
    }

    pub fn steam_lang(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "portuguese",
            AppLanguage::EnUs | AppLanguage::EnGb => "english",
            AppLanguage::EsEs => "spanish",
            AppLanguage::JaJp => "japanese",
        }
    }

    pub fn currency_code(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "BRL",
            AppLanguage::EnUs => "USD",
            AppLanguage::EsEs => "EUR",
            AppLanguage::EnGb => "GBP",
            AppLanguage::JaJp => "JPY",
        }
    }

    pub fn format_cents(&self, cents: u64) -> String {
        let major = cents / 100;
        let minor = cents % 100;
        match self {
            AppLanguage::PtBr => format!("R$ {},{:02}", major, minor),
            AppLanguage::EnUs => format!("${}.{:02}", major, minor),
            AppLanguage::EsEs => format!("{},{:02}€", major, minor),
            AppLanguage::EnGb => format!("£{}.{:02}", major, minor),
            AppLanguage::JaJp => format!("¥{}", major),
        }
    }

    pub fn unknown_user_label(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "Desconhecido",
            AppLanguage::EnUs | AppLanguage::EnGb => "Unknown",
            AppLanguage::EsEs => "Desconocido",
            AppLanguage::JaJp => "不明",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationMode {
    Off,
    #[serde(alias = "OnAnySale")]
    AllSales,
    FavoritesOnly,
    #[serde(alias = "OnBestPriceOnly")]
    BestPrice,
    Discount50,
    Discount75,
}

impl Default for NotificationMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenLinksIn {
    SteamClient,
    Browser,
}

impl Default for OpenLinksIn {
    fn default() -> Self {
        Self::SteamClient
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameSource {
    SteamWishlist,
    Manual,
}

impl Default for GameSource {
    fn default() -> Self {
        Self::Manual
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoadStatus {
    Pending,
    Loading,
    Loaded,
    Failed(String),
}

impl Default for LoadStatus {
    fn default() -> Self {
        Self::Pending
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PriceInfo {
    /// Currency code returned by Steam (e.g. "BRL")
    pub currency: String,
    /// Standard/base Steam price in cents (from `price_overview.initial`)
    pub base_cents: Option<u64>,
    /// Current Steam price in cents (from `price_overview.final`)
    pub current_cents: Option<u64>,
    /// Active Steam discount percentage (0..=100)
    pub discount_percent: u32,
    /// Formatted base price from Steam (e.g. "R$ 199,90")
    pub base_formatted: Option<String>,
    /// Formatted current price from Steam (e.g. "R$ 49,97")
    pub current_formatted: Option<String>,
    /// Whether the game is free-to-play
    pub is_free: bool,
    /// Historical lowest price ever found on CheapShark (in USD)
    pub historical_low_usd: Option<f64>,
    /// Historical maximum discount percentage (0..=100)
    #[serde(default)]
    pub historical_max_discount: Option<u32>,
    /// Unix timestamp of when the historical low occurred
    pub historical_low_date: Option<i64>,
    /// Last time CheapShark was queried for this game (used for 24h cooldown when not found)
    #[serde(default)]
    pub historical_checked_at: Option<DateTime<Utc>>,
    /// Lowest Steam price in cents observed locally across refreshes
    pub lowest_observed_cents: Option<u64>,
}

impl PriceInfo {
    pub fn is_on_sale(&self) -> bool {
        self.discount_percent > 0
    }

    /// Computes an accurate historical low in the selected store's currency cents.
    pub fn estimated_historical_low_cents(&self, usd_to_local: Option<f64>) -> Option<u64> {
        if self.is_free {
            return None;
        }
        // 1. Proportional discount against Steam's actual local base price
        if let (Some(base), Some(max_disc)) = (self.base_cents, self.historical_max_discount) {
            if base > 0 && max_disc > 0 {
                let factor = (100u64.saturating_sub(max_disc as u64)) as f64 / 100.0;
                return Some(((base as f64) * factor).round() as u64);
            }
        }
        // 2. Fallback: convert USD historical low using exchange rate
        if let (Some(usd), Some(rate)) = (self.historical_low_usd, usd_to_local) {
            return Some((usd * rate * 100.0).round().max(0.0) as u64);
        }
        None
    }

    /// Returns true ONLY when the game is currently on sale AND matches or beats
    /// its real recorded historical best discount.
    pub fn is_at_historical_low(&self, _usd_to_local: Option<f64>) -> bool {
        if self.is_free || !self.is_on_sale() {
            return false;
        }
        if let Some(max_disc) = self.historical_max_discount {
            if max_disc > 0 {
                return self.discount_percent >= max_disc;
            }
        }
        false
    }

    /// Returns true when the current sale is a **BRAND-NEW historical record**:
    /// - Current Steam discount strictly beats CheapShark's recorded max discount, OR
    /// - It matches the max discount AND CheapShark's record date was updated within the last 14 days
    ///   (meaning this ongoing sale itself set the new all-time low).
    pub fn is_new_historical_record(&self, _usd_to_local: Option<f64>) -> bool {
        if self.is_free || !self.is_on_sale() {
            return false;
        }
        let Some(max_disc) = self.historical_max_discount else {
            return false;
        };
        if max_disc == 0 {
            return false;
        }
        if self.discount_percent > max_disc {
            return true;
        }
        if self.discount_percent == max_disc {
            if let Some(ts) = self.historical_low_date {
                let now = Utc::now().timestamp();
                let age_secs = now.saturating_sub(ts);
                return ts <= now + 86_400 && age_secs <= 14 * 86_400;
            }
        }
        false
    }

    pub fn display_base_price(&self, lang: AppLanguage) -> String {
        if self.is_free {
            return match lang {
                AppLanguage::PtBr => "Gratuito",
                AppLanguage::EnUs | AppLanguage::EnGb => "Free",
                AppLanguage::EsEs => "Gratis",
                AppLanguage::JaJp => "無料",
            }
            .to_string();
        }
        if let Some(formatted) = &self.base_formatted {
            if !formatted.is_empty() {
                return formatted.clone();
            }
        }
        match self.base_cents {
            Some(c) => lang.format_cents(c),
            None => "—".to_string(),
        }
    }

    pub fn display_current_price(&self, lang: AppLanguage) -> String {
        if self.is_free {
            return match lang {
                AppLanguage::PtBr => "Gratuito",
                AppLanguage::EnUs | AppLanguage::EnGb => "Free",
                AppLanguage::EsEs => "Gratis",
                AppLanguage::JaJp => "無料",
            }
            .to_string();
        }
        if let Some(formatted) = &self.current_formatted {
            if !formatted.is_empty() {
                return formatted.clone();
            }
        }
        match self.current_cents {
            Some(c) => lang.format_cents(c),
            None => "—".to_string(),
        }
    }

    pub fn display_historical_low(
        &self,
        lang: AppLanguage,
        usd_to_local: Option<f64>,
    ) -> Option<String> {
        if self.is_free {
            return None;
        }

        let date_suffix = self
            .historical_low_date
            .and_then(|ts| Utc.timestamp_opt(ts, 0).single())
            .map(|dt| format!(" ({})", dt.with_timezone(&Local).format("%m/%Y")))
            .unwrap_or_default();

        if let Some(cents) = self.estimated_historical_low_cents(usd_to_local) {
            if let Some(max_disc) = self.historical_max_discount {
                if max_disc > 0 {
                    return Some(format!(
                        "{} (-{}%){}",
                        lang.format_cents(cents),
                        max_disc,
                        date_suffix
                    ));
                }
            }
            return Some(format!("~{}{}", lang.format_cents(cents), date_suffix));
        }

        // Never drop RECORDE if we have historical_low_usd even when exchange rate is unavailable
        if let Some(usd) = self.historical_low_usd {
            if let Some(max_disc) = self.historical_max_discount {
                if max_disc > 0 {
                    return Some(format!("US$ {:.2} (-{}%){}", usd, max_disc, date_suffix));
                }
            }
            return Some(format!("US$ {:.2}{}", usd, date_suffix));
        }

        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishlistGame {
    pub appid: u64,
    pub priority: u32,
    pub date_added: i64,
    pub name: Option<String>,
    pub header_image_url: Option<String>,
    pub cover_path: Option<PathBuf>,
    pub price: PriceInfo,
    pub status: LoadStatus,
    pub last_fetched_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub source: GameSource,
}

impl WishlistGame {
    pub fn new_pending(appid: u64, priority: u32, date_added: i64, source: GameSource) -> Self {
        Self {
            appid,
            priority,
            date_added,
            name: None,
            header_image_url: None,
            cover_path: None,
            price: PriceInfo::default(),
            status: LoadStatus::Pending,
            last_fetched_at: None,
            is_favorite: false,
            source,
        }
    }

    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .unwrap_or_else(|| format!("Carregando AppID {}...", self.appid))
    }
}

fn default_auto_refresh_minutes() -> u64 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub steam_id: String,
    #[serde(default)]
    pub steam_persona_name: Option<String>,
    #[serde(default)]
    pub steam_avatar_path: Option<PathBuf>,
    pub last_updated_at: Option<DateTime<Utc>>,
    pub usd_to_brl: Option<f64>,
    #[serde(default)]
    pub language: AppLanguage,
    #[serde(default = "default_auto_refresh_minutes")]
    pub auto_refresh_minutes: u64,
    #[serde(default)]
    pub notification_mode: NotificationMode,
    #[serde(default)]
    pub open_links_in: OpenLinksIn,
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default)]
    pub hide_dock_icon_on_close: bool,
    #[serde(default)]
    pub has_seen_welcome: bool,
    pub games: Vec<WishlistGame>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            steam_id: String::new(),
            steam_persona_name: None,
            steam_avatar_path: None,
            last_updated_at: None,
            usd_to_brl: None,
            language: AppLanguage::default(),
            auto_refresh_minutes: default_auto_refresh_minutes(),
            notification_mode: NotificationMode::default(),
            open_links_in: OpenLinksIn::default(),
            launch_at_login: false,
            hide_dock_icon_on_close: false,
            has_seen_welcome: false,
            games: Vec::new(),
        }
    }
}

impl AppState {
    pub fn formatted_last_updated(&self) -> String {
        match self.last_updated_at {
            Some(dt) => match self.language {
                AppLanguage::PtBr => dt.with_timezone(&Local).format("%d/%m/%Y às %H:%M").to_string(),
                AppLanguage::EsEs => dt.with_timezone(&Local).format("%d/%m/%Y %H:%M").to_string(),
                AppLanguage::EnUs => dt.with_timezone(&Local).format("%m/%d/%Y %I:%M %p").to_string(),
                AppLanguage::EnGb => dt.with_timezone(&Local).format("%d/%m/%Y %H:%M").to_string(),
                AppLanguage::JaJp => dt.with_timezone(&Local).format("%Y/%m/%d %H:%M").to_string(),
            },
            None => match self.language {
                AppLanguage::PtBr => "Nunca atualizado".to_string(),
                AppLanguage::EnUs | AppLanguage::EnGb => "Never updated".to_string(),
                AppLanguage::EsEs => "Nunca actualizado".to_string(),
                AppLanguage::JaJp => "未更新".to_string(),
            },
        }
    }

    pub fn on_sale_count(&self) -> usize {
        self.games
            .iter()
            .filter(|g| g.price.is_on_sale())
            .count()
    }

    pub fn historical_low_count(&self) -> usize {
        let rate = self.usd_to_brl;
        self.games
            .iter()
            .filter(|g| g.price.is_at_historical_low(rate))
            .count()
    }

    pub fn new_record_count(&self) -> usize {
        let rate = self.usd_to_brl;
        self.games
            .iter()
            .filter(|g| g.price.is_new_historical_record(rate))
            .count()
    }

    pub fn deep_discount_count(&self) -> usize {
        self.games
            .iter()
            .filter(|g| g.price.discount_percent >= 50)
            .count()
    }

    pub fn excellent_discount_count(&self) -> usize {
        self.games
            .iter()
            .filter(|g| g.price.discount_percent >= 75)
            .count()
    }

    pub fn free_count(&self) -> usize {
        self.games.iter().filter(|g| g.price.is_free).count()
    }

    pub fn favorite_count(&self) -> usize {
        self.games.iter().filter(|g| g.is_favorite).count()
    }

    pub fn manual_count(&self) -> usize {
        self.games
            .iter()
            .filter(|g| g.source == GameSource::Manual)
            .count()
    }
}
