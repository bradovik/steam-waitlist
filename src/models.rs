use chrono::{DateTime, Local, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppLanguage {
    PtBr,
    #[serde(alias = "EnGb")]
    EnUs,
    EsEs,
    JaJp,
}

impl Default for AppLanguage {
    fn default() -> Self {
        Self::PtBr
    }
}

impl AppLanguage {
    pub const ALL: [AppLanguage; 4] = [
        AppLanguage::PtBr,
        AppLanguage::EnUs,
        AppLanguage::EsEs,
        AppLanguage::JaJp,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "Português",
            AppLanguage::EnUs => "English",
            AppLanguage::EsEs => "Español",
            AppLanguage::JaJp => "日本語",
        }
    }

    pub fn short_code(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "PT",
            AppLanguage::EnUs => "EN",
            AppLanguage::EsEs => "ES",
            AppLanguage::JaJp => "JA",
        }
    }

    pub fn steam_lang(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "portuguese",
            AppLanguage::EnUs => "english",
            AppLanguage::EsEs => "spanish",
            AppLanguage::JaJp => "japanese",
        }
    }

    pub fn unknown_user_label(&self) -> &'static str {
        match self {
            AppLanguage::PtBr => "Desconhecido",
            AppLanguage::EnUs => "Unknown",
            AppLanguage::EsEs => "Desconocido",
            AppLanguage::JaJp => "不明",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StoreCurrency {
    Brl,
    Usd,
    Eur,
    Gbp,
    Jpy,
}

impl Default for StoreCurrency {
    fn default() -> Self {
        Self::Brl
    }
}

fn format_thousands(n: u64, sep: char) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(b as char);
    }
    out
}

impl StoreCurrency {
    pub const ALL: [StoreCurrency; 5] = [
        StoreCurrency::Brl,
        StoreCurrency::Usd,
        StoreCurrency::Eur,
        StoreCurrency::Gbp,
        StoreCurrency::Jpy,
    ];

    pub fn flag(&self) -> &'static str {
        match self {
            StoreCurrency::Brl => "🇧🇷",
            StoreCurrency::Usd => "🇺🇸",
            StoreCurrency::Eur => "🇪🇺",
            StoreCurrency::Gbp => "🇬🇧",
            StoreCurrency::Jpy => "🇯🇵",
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            StoreCurrency::Brl => "BRL",
            StoreCurrency::Usd => "USD",
            StoreCurrency::Eur => "EUR",
            StoreCurrency::Gbp => "GBP",
            StoreCurrency::Jpy => "JPY",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            StoreCurrency::Brl => "Real (R$)",
            StoreCurrency::Usd => "US Dollar ($)",
            StoreCurrency::Eur => "Euro (€)",
            StoreCurrency::Gbp => "British Pound (£)",
            StoreCurrency::Jpy => "Japanese Yen (¥)",
        }
    }

    pub fn steam_cc(&self) -> &'static str {
        match self {
            StoreCurrency::Brl => "br",
            StoreCurrency::Usd => "us",
            StoreCurrency::Eur => "de",
            StoreCurrency::Gbp => "gb",
            StoreCurrency::Jpy => "jp",
        }
    }

    pub fn placeholder_example(&self) -> &'static str {
        match self {
            StoreCurrency::Brl => "R$ 100,00",
            StoreCurrency::Usd => "$30.00",
            StoreCurrency::Eur => "30,00€",
            StoreCurrency::Gbp => "£25.00",
            StoreCurrency::Jpy => "¥3,000",
        }
    }

    pub fn has_decimals(&self) -> bool {
        !matches!(self, StoreCurrency::Jpy)
    }

    pub fn format_cents(&self, cents: u64) -> String {
        let major = cents / 100;
        let minor = cents % 100;
        match self {
            StoreCurrency::Brl => format!("R$ {},{:02}", format_thousands(major, '.'), minor),
            StoreCurrency::Usd => format!("${}.{:02}", format_thousands(major, ','), minor),
            StoreCurrency::Eur => format!("{},{:02}€", format_thousands(major, '.'), minor),
            StoreCurrency::Gbp => format!("£{}.{:02}", format_thousands(major, ','), minor),
            StoreCurrency::Jpy => format!("¥{}", format_thousands(major, ',')),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseVerdict {
    BuyNow,
    GoodDeal,
    Wait,
}

impl PurchaseVerdict {
    pub fn label(&self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (PurchaseVerdict::BuyNow, AppLanguage::PtBr) => "COMPRAR",
            (PurchaseVerdict::BuyNow, AppLanguage::EsEs) => "COMPRAR",
            (PurchaseVerdict::BuyNow, AppLanguage::JaJp) => "買い",
            (PurchaseVerdict::BuyNow, _) => "BUY",

            (PurchaseVerdict::GoodDeal, AppLanguage::PtBr) => "VALE",
            (PurchaseVerdict::GoodDeal, AppLanguage::EsEs) => "BIEN",
            (PurchaseVerdict::GoodDeal, AppLanguage::JaJp) => "お得",
            (PurchaseVerdict::GoodDeal, _) => "GOOD",

            (PurchaseVerdict::Wait, AppLanguage::PtBr) => "AGUARDAR",
            (PurchaseVerdict::Wait, AppLanguage::EsEs) => "ESPERAR",
            (PurchaseVerdict::Wait, AppLanguage::JaJp) => "待つ",
            (PurchaseVerdict::Wait, _) => "WAIT",
        }
    }

    pub fn description(&self, lang: AppLanguage, hist_max_disc: Option<u32>) -> String {
        match (self, lang) {
            (PurchaseVerdict::BuyNow, AppLanguage::PtBr) => {
                "Ótimo momento — renovou ou superou o menor preço histórico.".to_string()
            }
            (PurchaseVerdict::BuyNow, AppLanguage::EsEs) => {
                "Excelente momento — superó o renovó el mínimo histórico.".to_string()
            }
            (PurchaseVerdict::BuyNow, AppLanguage::JaJp) => {
                "絶好の買い時です — 過去最安値を更新しています。".to_string()
            }
            (PurchaseVerdict::BuyNow, _) => {
                "Great timing — set a brand-new historical all-time low.".to_string()
            }

            (PurchaseVerdict::GoodDeal, AppLanguage::PtBr) => {
                "Desconto sólido e próximo do menor preço já registrado.".to_string()
            }
            (PurchaseVerdict::GoodDeal, AppLanguage::EsEs) => {
                "Buen descuento, cercano al mínimo histórico registrado.".to_string()
            }
            (PurchaseVerdict::GoodDeal, AppLanguage::JaJp) => {
                "過去最安値に近いお得なセール価格です。".to_string()
            }
            (PurchaseVerdict::GoodDeal, _) => {
                "Solid discount close to its historical lowest price.".to_string()
            }

            (PurchaseVerdict::Wait, AppLanguage::PtBr) => match hist_max_disc {
                Some(d) => format!(
                    "Já chegou a -{}% no histórico — costuma ficar bem mais barato em outras promoções.",
                    d
                ),
                None => "Costuma entrar com desconto maior em promoções futuras.".to_string(),
            },
            (PurchaseVerdict::Wait, AppLanguage::EsEs) => match hist_max_disc {
                Some(d) => format!(
                    "Ya llegó a -{}% en su historial — suele bajar más en otras rebajas.",
                    d
                ),
                None => "Suele tener mayores descuentos en futuras rebajas.".to_string(),
            },
            (PurchaseVerdict::Wait, AppLanguage::JaJp) => match hist_max_disc {
                Some(d) => format!(
                    "過去に -{}% まで下がった実績があります — 次のセールを待つのがおすすめです。",
                    d
                ),
                None => "今後のセールでさらに安くなる可能性があります。".to_string(),
            },
            (PurchaseVerdict::Wait, _) => match hist_max_disc {
                Some(d) => format!(
                    "Previously hit -{}% off — usually drops much lower in major sales.",
                    d
                ),
                None => "Usually drops deeper in future sales.".to_string(),
            },
        }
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceHistoryPoint {
    pub timestamp: i64,
    pub price_cents: u64,
    pub discount_percent: u32,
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
    /// Cheapest authorized non-Steam store (e.g. Nuuvem, Fanatical, GreenManGaming)
    #[serde(default)]
    pub best_external_store: Option<String>,
    #[serde(default)]
    pub best_external_price_usd: Option<f64>,
    #[serde(default)]
    pub best_external_deal_id: Option<String>,
    /// Lowest Steam price in cents observed locally across refreshes
    pub lowest_observed_cents: Option<u64>,
    /// Observed local price history timeline (populated automatically on each refresh)
    #[serde(default)]
    pub price_history: Vec<PriceHistoryPoint>,
}

impl PriceInfo {
    pub fn record_price_point(&mut self, cents: u64, discount_percent: u32) {
        let now = Utc::now().timestamp();
        if let Some(last) = self.price_history.last_mut() {
            if last.price_cents == cents && last.discount_percent == discount_percent {
                // Keep timeline compact when price hasn't changed
                return;
            }
            if now.saturating_sub(last.timestamp) < 60 {
                last.price_cents = cents;
                last.discount_percent = discount_percent;
                last.timestamp = now;
                return;
            }
        }
        self.price_history.push(PriceHistoryPoint {
            timestamp: now,
            price_cents: cents,
            discount_percent,
        });
        if self.price_history.len() > 90 {
            let drain_count = self.price_history.len() - 90;
            self.price_history.drain(0..drain_count);
        }
    }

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

    /// Returns `(store_name, estimated_local_cents, deal_id)` ONLY when an authorized external
    /// store is at least 5% cheaper than the current Steam price after currency conversion.
    pub fn cheaper_external_deal(&self, usd_to_local: Option<f64>) -> Option<(&str, u64, &str)> {
        if self.is_free {
            return None;
        }
        let steam_cents = self.current_cents?;
        if steam_cents == 0 {
            return None;
        }
        let store = self.best_external_store.as_deref()?;
        let usd = self.best_external_price_usd?;
        let deal_id = self.best_external_deal_id.as_deref()?;
        let rate = usd_to_local?;
        let ext_cents = (usd * rate * 100.0).round().max(0.0) as u64;
        if ext_cents == 0 {
            return None;
        }
        // Only show when meaningfully cheaper (>= 5% savings vs Steam)
        let threshold = ((steam_cents as f64) * 0.95).round() as u64;
        if ext_cents < threshold {
            Some((store, ext_cents, deal_id))
        } else {
            None
        }
    }

    pub fn display_base_price(&self, lang: AppLanguage, currency: StoreCurrency) -> String {
        if self.is_free {
            return match lang {
                AppLanguage::PtBr => "Gratuito",
                AppLanguage::EnUs => "Free",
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
            Some(c) => currency.format_cents(c),
            None => "—".to_string(),
        }
    }

    pub fn display_current_price(&self, lang: AppLanguage, currency: StoreCurrency) -> String {
        if self.is_free {
            return match lang {
                AppLanguage::PtBr => "Gratuito",
                AppLanguage::EnUs => "Free",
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
            Some(c) => currency.format_cents(c),
            None => "—".to_string(),
        }
    }

    pub fn display_historical_low(
        &self,
        currency: StoreCurrency,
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
                        currency.format_cents(cents),
                        max_disc,
                        date_suffix
                    ));
                }
            }
            return Some(format!("~{}{}", currency.format_cents(cents), date_suffix));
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

    /// Computes a clear purchase verdict:
    /// - `BuyNow`: brand-new historical record
    /// - `GoodDeal`: matched historical all-time low
    /// - `Wait`: currently on sale, but historical max discount is at least 15 percentage points deeper
    pub fn purchase_verdict(&self, usd_to_local: Option<f64>) -> Option<PurchaseVerdict> {
        if self.price.is_free {
            return None;
        }
        if self.price.is_new_historical_record(usd_to_local) {
            return Some(PurchaseVerdict::BuyNow);
        }
        if self.price.is_at_historical_low(usd_to_local) {
            return Some(PurchaseVerdict::GoodDeal);
        }
        if self.price.is_on_sale() {
            if let Some(max_disc) = self.price.historical_max_discount {
                if max_disc >= self.price.discount_percent.saturating_add(15) {
                    return Some(PurchaseVerdict::Wait);
                }
            }
        }
        None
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

fn default_true() -> bool {
    true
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
    #[serde(default)]
    pub currency: StoreCurrency,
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
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub dismissed_update_version: Option<String>,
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
            currency: StoreCurrency::default(),
            auto_refresh_minutes: default_auto_refresh_minutes(),
            notification_mode: NotificationMode::default(),
            open_links_in: OpenLinksIn::default(),
            launch_at_login: false,
            hide_dock_icon_on_close: false,
            has_seen_welcome: false,
            auto_check_updates: true,
            dismissed_update_version: None,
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
                AppLanguage::JaJp => dt.with_timezone(&Local).format("%Y/%m/%d %H:%M").to_string(),
            },
            None => match self.language {
                AppLanguage::PtBr => "Nunca atualizado".to_string(),
                AppLanguage::EnUs => "Never updated".to_string(),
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
