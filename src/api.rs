use crate::models::{AppLanguage, PriceInfo, StoreCurrency};
use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const USER_AGENT: &str = "Waitlist/0.1 (Rust; GPUI)";
const STEAM_ID64_BASE: u64 = 76561197960265728;

fn url_decode_component(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (
                    (bytes[i + 1] as char).to_digit(16),
                    (bytes[i + 2] as char).to_digit(16),
                ) {
                    out.push(((hi << 4) | lo) as u8);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn url_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct SteamSearchResult {
    pub appid: u64,
    pub name: String,
    pub price_formatted: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StoreSearchResponse {
    #[serde(default)]
    items: Vec<StoreSearchItem>,
}

#[derive(Debug, Deserialize)]
struct StoreSearchItem {
    id: u64,
    name: String,
    price: Option<StoreSearchPrice>,
}

#[derive(Debug, Deserialize)]
struct StoreSearchPrice {
    #[serde(rename = "final")]
    final_price: u64,
}

/// Searches games directly on Steam Store (`store.steampowered.com/api/storesearch`)
/// without needing any API key, using the active store country & language.
pub fn search_steam_games(
    query: &str,
    lang: AppLanguage,
    currency: StoreCurrency,
) -> Result<Vec<SteamSearchResult>> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let encoded = url_encode_query(trimmed);
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l={}&cc={}",
        encoded,
        lang.steam_lang(),
        currency.steam_cc()
    );

    let agent = http_agent();
    let resp: StoreSearchResponse = agent
        .get(&url)
        .call()
        .with_context(|| format!("Falha ao buscar '{}' na Steam", trimmed))?
        .into_json()
        .context("Resposta JSON inválida da busca da Steam")?;

    Ok(resp
        .items
        .into_iter()
        .take(8)
        .map(|item| {
            let price_formatted = item.price.map(|p| {
                if p.final_price == 0 {
                    match lang {
                        AppLanguage::PtBr => "Gratuito",
                        AppLanguage::EnUs => "Free",
                        AppLanguage::EsEs => "Gratis",
                        AppLanguage::JaJp => "無料",
                    }
                    .to_string()
                } else {
                    currency.format_cents(p.final_price)
                }
            });
            SteamSearchResult {
                appid: item.id,
                name: item.name,
                price_formatted,
            }
        })
        .collect())
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(15))
        .user_agent(USER_AGENT)
        .build()
}

/// Validates a 17-digit SteamID64 (ID only, no URL parsing).
pub fn normalize_steam_id(input: &str) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("Informe o SteamID64 (17 dígitos)."));
    }

    if trimmed.len() == 17 && trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Ok(trimmed.to_string());
    }

    Err(anyhow!(
        "SteamID64 inválido. Informe apenas os 17 dígitos do seu SteamID (ex: 76561198000000000)."
    ))
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawWishlistItem {
    pub appid: u64,
    #[serde(default)]
    pub priority: u32,
    #[serde(default)]
    pub date_added: i64,
}

#[derive(Debug, Deserialize)]
struct WishlistResponseEnvelope {
    response: WishlistResponseBody,
}

#[derive(Debug, Deserialize)]
struct WishlistResponseBody {
    #[serde(default)]
    items: Vec<RawWishlistItem>,
}

/// Fetches all AppIDs in a public Steam account's wishlist using Steam's
/// `IWishlistService/GetWishlist/v1` endpoint (no API key required).
pub fn fetch_wishlist(steam_id64: &str) -> Result<Vec<RawWishlistItem>> {
    let url = format!(
        "https://api.steampowered.com/IWishlistService/GetWishlist/v1/?steamid={}",
        steam_id64
    );

    let agent = http_agent();
    let envelope: WishlistResponseEnvelope = agent
        .get(&url)
        .call()
        .with_context(|| format!("Falha ao consultar wishlist na Steam para {}", steam_id64))?
        .into_json()
        .context("Falha ao interpretar resposta JSON da wishlist da Steam")?;

    let mut items = envelope.response.items;
    if items.is_empty() {
        return Err(anyhow!(
            "Nenhum jogo encontrado na wishlist. Verifique se o SteamID64 está correto e se o perfil/Detalhes de jogos estão públicos."
        ));
    }

    // Sort by wishlist priority (priority 0 = unranked, put after ranked items, then by date_added desc)
    items.sort_by(|a, b| match (a.priority == 0, b.priority == 0) {
        (false, true) => std::cmp::Ordering::Less,
        (true, false) => std::cmp::Ordering::Greater,
        (false, false) => a.priority.cmp(&b.priority),
        (true, true) => b.date_added.cmp(&a.date_added),
    });

    Ok(items)
}

#[derive(Debug, Clone)]
pub struct SteamAppDetails {
    pub name: String,
    pub header_image: Option<String>,
    pub price: PriceInfo,
}

#[derive(Debug, Deserialize)]
struct StoreAppEnvelope {
    success: bool,
    data: Option<StoreAppData>,
}

#[derive(Debug, Deserialize)]
struct StoreAppData {
    name: String,
    header_image: Option<String>,
    #[serde(default)]
    is_free: bool,
    price_overview: Option<SteamPriceOverview>,
}

#[derive(Debug, Deserialize)]
struct SteamPriceOverview {
    #[serde(default)]
    currency: String,
    initial: u64,
    #[serde(rename = "final")]
    final_price: u64,
    #[serde(default)]
    discount_percent: u32,
    #[serde(default)]
    initial_formatted: String,
    #[serde(default)]
    final_formatted: String,
}

/// Fetches game name, cover image URL, and Steam store pricing for the selected country/language.
pub fn fetch_steam_app_details(
    appid: u64,
    lang: AppLanguage,
    currency: StoreCurrency,
) -> Result<SteamAppDetails> {
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={}&cc={}&l={}",
        appid,
        currency.steam_cc(),
        lang.steam_lang()
    );

    let agent = http_agent();
    let map: HashMap<String, StoreAppEnvelope> = agent
        .get(&url)
        .call()
        .with_context(|| format!("Falha ao buscar detalhes do AppID {} na Steam", appid))?
        .into_json()
        .with_context(|| format!("JSON inválido da Steam para AppID {}", appid))?;

    let envelope = map
        .get(&appid.to_string())
        .ok_or_else(|| anyhow!("Resposta da Steam não contém AppID {}", appid))?;

    if !envelope.success {
        return Err(anyhow!(
            "Steam não retornou dados públicos para o AppID {}",
            appid
        ));
    }

    let data = envelope
        .data
        .as_ref()
        .ok_or_else(|| anyhow!("Dados vazios para AppID {}", appid))?;

    let mut price = PriceInfo {
        is_free: data.is_free,
        ..Default::default()
    };

    if let Some(po) = &data.price_overview {
        price.currency = po.currency.clone();
        price.base_cents = Some(po.initial);
        price.current_cents = Some(po.final_price);
        price.discount_percent = po.discount_percent;
        price.base_formatted = if po.initial_formatted.is_empty() {
            Some(currency.format_cents(po.initial))
        } else {
            Some(po.initial_formatted.clone())
        };
        price.current_formatted = if po.final_formatted.is_empty() {
            Some(currency.format_cents(po.final_price))
        } else {
            Some(po.final_formatted.clone())
        };
        price.lowest_observed_cents = Some(po.final_price);
    }

    Ok(SteamAppDetails {
        name: data.name.clone(),
        header_image: data.header_image.clone(),
        price,
    })
}

#[derive(Debug, Deserialize)]
struct PriceOnlyEnvelope {
    success: bool,
    data: Option<serde_json::Value>,
}

/// Fast batch price refresh for multiple AppIDs in a single HTTP request using
/// `filters=price_overview` for the selected country/currency.
pub fn fetch_batch_prices(
    appids: &[u64],
    currency: StoreCurrency,
) -> Result<HashMap<u64, PriceInfo>> {
    if appids.is_empty() {
        return Ok(HashMap::new());
    }

    let joined = appids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={}&cc={}&filters=price_overview",
        joined,
        currency.steam_cc()
    );

    let agent = http_agent();
    let map: HashMap<String, PriceOnlyEnvelope> = agent
        .get(&url)
        .call()
        .context("Falha ao atualizar preços em lote na Steam")?
        .into_json()
        .context("JSON inválido na atualização de preços em lote")?;

    let mut out = HashMap::new();
    for (id_str, env) in map {
        let Ok(appid) = id_str.parse::<u64>() else {
            continue;
        };
        if !env.success {
            continue;
        }
        let Some(data_val) = env.data else {
            continue;
        };
        if let Some(po_val) = data_val.get("price_overview") {
            if let Ok(po) = serde_json::from_value::<SteamPriceOverview>(po_val.clone()) {
                let mut price = PriceInfo::default();
                price.currency = po.currency;
                price.base_cents = Some(po.initial);
                price.current_cents = Some(po.final_price);
                price.discount_percent = po.discount_percent;
                price.base_formatted = if po.initial_formatted.is_empty() {
                    Some(currency.format_cents(po.initial))
                } else {
                    Some(po.initial_formatted)
                };
                price.current_formatted = if po.final_formatted.is_empty() {
                    Some(currency.format_cents(po.final_price))
                } else {
                    Some(po.final_formatted)
                };
                price.lowest_observed_cents = Some(po.final_price);
                out.insert(appid, price);
            }
        }
    }

    Ok(out)
}

/// Downloads cover image bytes from Steam's CDN.
pub fn download_cover_image(url: &str) -> Result<Vec<u8>> {
    let agent = http_agent();
    let response = agent
        .get(url)
        .call()
        .with_context(|| format!("Falha ao baixar capa {}", url))?;

    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(10 * 1024 * 1024) // 10 MB safety cap
        .read_to_end(&mut bytes)
        .context("Falha ao ler bytes da imagem de capa")?;

    Ok(bytes)
}

#[derive(Debug, Clone)]
pub struct HistoricalLowInfo {
    pub price_usd: Option<f64>,
    pub max_discount_percent: Option<u32>,
    pub date: Option<i64>,
    pub best_external_store: Option<String>,
    pub best_external_price_usd: Option<f64>,
    pub best_external_deal_id: Option<String>,
}

fn clean_title_for_search(title: &str) -> String {
    title
        .replace('™', "")
        .replace('®', "")
        .replace('©', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Deserialize)]
struct CheapSharkSearchItem {
    #[serde(rename = "gameID")]
    game_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CheapSharkDeal {
    #[serde(rename = "storeID", default)]
    store_id: String,
    #[serde(rename = "dealID", default)]
    deal_id: String,
    #[serde(default)]
    price: Option<String>,
    #[serde(rename = "retailPrice", default)]
    retail_price: Option<String>,
}

fn cheapshark_official_store_name(store_id: &str) -> Option<&'static str> {
    match store_id {
        "2" => Some("GamersGate"),
        "3" => Some("GreenManGaming"),
        "7" => Some("GOG"),
        "11" => Some("Humble Store"),
        "15" => Some("Fanatical"),
        "21" => Some("WinGameStore"),
        "23" => Some("GameBillet"),
        "24" => Some("Voidu"),
        "25" => Some("Epic Games"),
        "27" => Some("Gamesplanet"),
        "28" => Some("Gamesload"),
        "29" => Some("2Game"),
        "30" => Some("IndieGala"),
        "33" => Some("DLGamer"),
        "34" => Some("Noctre"),
        "35" => Some("DreamGame"),
        "36" => Some("Nuuvem"),
        _ => None,
    }
}

#[derive(Debug, Deserialize)]
struct CheapSharkGameLookup {
    #[serde(rename = "cheapestPriceEver")]
    cheapest_price_ever: Option<CheapSharkCheapestEver>,
    #[serde(default)]
    deals: Vec<CheapSharkDeal>,
}

#[derive(Debug, Deserialize)]
struct CheapSharkCheapestEver {
    price: String,
    date: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheapSharkErr {
    RateLimited,
    Other,
}

#[derive(Debug, Clone)]
pub enum CheapSharkLookup {
    Found(HistoricalLowInfo),
    NotFound,
    RateLimited,
    Error,
}

/// Fast non-blocking CheapShark GET helper: detects HTTP 429 immediately so the
/// caller's circuit breaker can pause cleanly without stalling the UI for 10+ seconds per game.
fn cheapshark_get_json<T: serde::de::DeserializeOwned>(
    agent: &ureq::Agent,
    url: &str,
) -> std::result::Result<T, CheapSharkErr> {
    match agent.get(url).call() {
        Ok(resp) => resp
            .into_json::<T>()
            .map_err(|_| CheapSharkErr::Other),
        Err(ureq::Error::Status(429, _)) => Err(CheapSharkErr::RateLimited),
        Err(_) => Err(CheapSharkErr::Other),
    }
}

/// Step 1 of CheapShark lookup: resolves a Steam AppID (or cleaned title fallback)
/// to a CheapShark `gameID`.
pub fn lookup_cheapshark_game_id(
    appid: u64,
    game_title: Option<&str>,
) -> std::result::Result<Option<String>, CheapSharkErr> {
    let agent = http_agent();
    let search_url = format!(
        "https://www.cheapshark.com/api/1.0/games?steamAppID={}",
        appid
    );

    let mut items: Vec<CheapSharkSearchItem> = cheapshark_get_json(&agent, &search_url)?;

    if items.is_empty() {
        if let Some(title) = game_title {
            let cleaned = clean_title_for_search(title);
            if !cleaned.is_empty() {
                let title_url = format!(
                    "https://www.cheapshark.com/api/1.0/games?title={}&exact=1&limit=3",
                    url_encode_query(&cleaned)
                );
                items = cheapshark_get_json(&agent, &title_url)?;
            }
        }
    }

    Ok(items.into_iter().next().and_then(|item| item.game_id))
}

fn parse_cheapshark_lookup(detail: CheapSharkGameLookup) -> Option<HistoricalLowInfo> {
    let ever = detail.cheapest_price_ever?;
    let price_usd = ever.price.parse::<f64>().ok()?;
    let retail_usd = detail
        .deals
        .iter()
        .filter_map(|d| d.retail_price.as_deref()?.parse::<f64>().ok())
        .find(|&p| p > 0.0);

    let max_discount_percent = retail_usd.and_then(|retail| {
        if retail > 0.0 && price_usd <= retail {
            let pct = ((1.0 - (price_usd / retail)) * 100.0).round() as u32;
            Some(pct.min(100))
        } else {
            None
        }
    });

    // Find cheapest active non-Steam authorized store deal (e.g. Nuuvem, Fanatical, GMG, Humble)
    let mut best_ext: Option<(String, f64, String)> = None;
    for d in &detail.deals {
        if d.store_id == "1" || d.deal_id.is_empty() {
            continue;
        }
        let Some(store_name) = cheapshark_official_store_name(&d.store_id) else {
            continue;
        };
        let Some(deal_price) = d.price.as_deref().and_then(|s| s.parse::<f64>().ok()) else {
            continue;
        };
        if deal_price <= 0.0 {
            continue;
        }
        let is_better = match &best_ext {
            Some((_, prev, _)) => deal_price < *prev,
            None => true,
        };
        if is_better {
            best_ext = Some((store_name.to_string(), deal_price, d.deal_id.clone()));
        }
    }

    let (best_external_store, best_external_price_usd, best_external_deal_id) = match best_ext {
        Some((s, p, id)) => (Some(s), Some(p), Some(id)),
        None => (None, None, None),
    };

    Some(HistoricalLowInfo {
        price_usd: Some(price_usd),
        max_discount_percent,
        date: Some(ever.date),
        best_external_store,
        best_external_price_usd,
        best_external_deal_id,
    })
}

/// Step 2 of CheapShark lookup: fetches historical lows for up to 25 CheapShark `gameID`s
/// in ONE single HTTP request (`?ids=id1,id2,...`), drastically reducing rate-limit pressure.
pub fn fetch_cheapshark_batch_details(
    game_ids: &[String],
) -> std::result::Result<HashMap<String, HistoricalLowInfo>, CheapSharkErr> {
    if game_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let agent = http_agent();
    let joined = game_ids.join(",");
    let url = format!("https://www.cheapshark.com/api/1.0/games?ids={}", joined);
    let raw_map: HashMap<String, CheapSharkGameLookup> = cheapshark_get_json(&agent, &url)?;

    let mut out = HashMap::with_capacity(raw_map.len());
    for (gid, detail) in raw_map {
        if let Some(info) = parse_cheapshark_lookup(detail) {
            out.insert(gid, info);
        }
    }
    Ok(out)
}

/// Single-game convenience helper (used when adding an individual game).
pub fn fetch_historical_low(appid: u64, game_title: Option<&str>) -> CheapSharkLookup {
    let game_id = match lookup_cheapshark_game_id(appid, game_title) {
        Ok(Some(id)) => id,
        Ok(None) => return CheapSharkLookup::NotFound,
        Err(CheapSharkErr::RateLimited) => return CheapSharkLookup::RateLimited,
        Err(CheapSharkErr::Other) => return CheapSharkLookup::Error,
    };

    match fetch_cheapshark_batch_details(&[game_id.clone()]) {
        Ok(mut map) => match map.remove(&game_id) {
            Some(info) => CheapSharkLookup::Found(info),
            None => CheapSharkLookup::NotFound,
        },
        Err(CheapSharkErr::RateLimited) => CheapSharkLookup::RateLimited,
        Err(CheapSharkErr::Other) => CheapSharkLookup::Error,
    }
}

#[derive(Debug, Deserialize)]
struct ExchangeRateResponse {
    rates: Option<HashMap<String, f64>>,
}

/// Fetches current USD -> local currency exchange rate for the selected store currency.
pub fn fetch_usd_exchange_rate(currency: StoreCurrency) -> Option<f64> {
    if currency.code() == "USD" {
        return Some(1.0);
    }
    let agent = http_agent();
    let resp = agent
        .get("https://open.er-api.com/v6/latest/USD")
        .call()
        .ok()?;
    let parsed: ExchangeRateResponse = resp.into_json().ok()?;
    parsed.rates?.get(currency.code()).copied()
}

#[derive(Debug, Clone)]
pub struct SteamProfileInfo {
    pub persona_name: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MiniProfileResponse {
    #[serde(default)]
    persona_name: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
}

/// Best-effort fetch of public Steam persona name and avatar URL via Steam's
/// `miniprofile/<account_id>/json` endpoint (no API key required).
pub fn fetch_steam_profile(steam_id64: &str) -> Option<SteamProfileInfo> {
    let id_num: u64 = steam_id64.trim().parse().ok()?;
    let account_id = id_num.checked_sub(STEAM_ID64_BASE)?;
    let url = format!(
        "https://steamcommunity.com/miniprofile/{}/json",
        account_id
    );

    let agent = http_agent();
    let resp: MiniProfileResponse = agent.get(&url).call().ok()?.into_json().ok()?;

    let persona_name = resp
        .persona_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let avatar_url = resp
        .avatar_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if persona_name.is_none() && avatar_url.is_none() {
        return None;
    }

    Some(SteamProfileInfo {
        persona_name,
        avatar_url,
    })
}

/// Localhost callback session for Steam OpenID 2.0 ("Sign in through Steam").
pub struct SteamOpenIdSession {
    listener: TcpListener,
    pub auth_url: String,
}

impl SteamOpenIdSession {
    pub fn start() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .context("Falha ao abrir porta local para login da Steam")?;
        let port = listener
            .local_addr()
            .context("Falha ao obter porta local")?
            .port();
        listener
            .set_nonblocking(true)
            .context("Falha ao configurar socket local")?;

        let return_to = format!("http://127.0.0.1:{}/callback", port);
        let realm = format!("http://127.0.0.1:{}/", port);
        let ns = "http://specs.openid.net/auth/2.0";
        let id_select = "http://specs.openid.net/auth/2.0/identifier_select";

        let auth_url = format!(
            "https://steamcommunity.com/openid/login?openid.ns={}&openid.mode=checkid_setup&openid.return_to={}&openid.realm={}&openid.identity={}&openid.claimed_id={}",
            url_encode_query(ns),
            url_encode_query(&return_to),
            url_encode_query(&realm),
            url_encode_query(id_select),
            url_encode_query(id_select),
        );

        Ok(Self { listener, auth_url })
    }

    /// Waits for Steam's browser redirect to `127.0.0.1:<port>/callback`, verifies the OpenID 2.0
    /// signature directly with Steam (`check_authentication`), and returns the verified SteamID64.
    pub fn wait_for_callback(
        self,
        lang: AppLanguage,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<String> {
        let started = Instant::now();
        let timeout = Duration::from_secs(180);

        loop {
            if cancel_flag.load(Ordering::Relaxed) {
                return Err(anyhow!(match lang {
                    AppLanguage::PtBr => "Login com a Steam cancelado.",
                    AppLanguage::EsEs => "Inicio de sesión con Steam cancelado.",
                    AppLanguage::JaJp => "Steamログインがキャンセルされました。",
                    _ => "Steam sign-in cancelled.",
                }));
            }

            if started.elapsed() > timeout {
                return Err(anyhow!(match lang {
                    AppLanguage::PtBr => "Tempo limite excedido aguardando login da Steam.",
                    AppLanguage::EsEs => "Tiempo de espera agotado para iniciar sesión en Steam.",
                    AppLanguage::JaJp => "Steamログインがタイムアウトしました。",
                    _ => "Timed out waiting for Steam sign-in.",
                }));
            }

            match self.listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                    let mut buf = [0u8; 16384];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        continue;
                    }

                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first_line = req.lines().next().unwrap_or("");
                    let target = first_line.split_whitespace().nth(1).unwrap_or("");

                    if !target.starts_with("/callback") {
                        let _ = stream
                            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
                        continue;
                    }

                    let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
                    let params: Vec<(String, String)> = query
                        .split('&')
                        .filter(|pair| !pair.is_empty())
                        .map(|pair| match pair.split_once('=') {
                            Some((k, v)) => (url_decode_component(k), url_decode_component(v)),
                            None => (url_decode_component(pair), String::new()),
                        })
                        .collect();

                    let get_param = |key: &str| -> Option<&str> {
                        params
                            .iter()
                            .find(|(k, _)| k == key)
                            .map(|(_, v)| v.as_str())
                    };

                    if get_param("openid.mode") != Some("id_res") {
                        send_callback_html(&mut stream, lang, false);
                        return Err(anyhow!(match lang {
                            AppLanguage::PtBr => "Login com a Steam não foi concluído.",
                            AppLanguage::EsEs => "No se completó el inicio de sesión en Steam.",
                            AppLanguage::JaJp => "Steamログインが完了しませんでした。",
                            _ => "Steam sign-in was not completed.",
                        }));
                    }

                    // Verify signature directly with Steam OpenID endpoint
                    let verify_body: String = params
                        .iter()
                        .filter(|(k, _)| k.starts_with("openid."))
                        .map(|(k, v)| {
                            let val = if k == "openid.mode" {
                                "check_authentication"
                            } else {
                                v.as_str()
                            };
                            format!("{}={}", url_encode_query(k), url_encode_query(val))
                        })
                        .collect::<Vec<_>>()
                        .join("&");

                    let agent = http_agent();
                    let verify_text = agent
                        .post("https://steamcommunity.com/openid/login")
                        .set("Content-Type", "application/x-www-form-urlencoded")
                        .send_string(&verify_body)
                        .ok()
                        .and_then(|r| r.into_string().ok())
                        .unwrap_or_default();

                    if !verify_text.contains("is_valid:true") {
                        send_callback_html(&mut stream, lang, false);
                        return Err(anyhow!(match lang {
                            AppLanguage::PtBr => "Falha ao validar autenticação com a Steam.",
                            AppLanguage::EsEs => "Error al validar la autenticación con Steam.",
                            AppLanguage::JaJp => "Steam認証の検証に失敗しました。",
                            _ => "Failed to verify Steam authentication.",
                        }));
                    }

                    let claimed = get_param("openid.claimed_id").unwrap_or("");
                    let raw_id = claimed
                        .strip_prefix("https://steamcommunity.com/openid/id/")
                        .or_else(|| claimed.strip_prefix("http://steamcommunity.com/openid/id/"))
                        .unwrap_or("");

                    match normalize_steam_id(raw_id) {
                        Ok(steam_id) => {
                            send_callback_html(&mut stream, lang, true);
                            return Ok(steam_id);
                        }
                        Err(err) => {
                            send_callback_html(&mut stream, lang, false);
                            return Err(err);
                        }
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(err) => {
                    return Err(err).context("Erro ao aguardar resposta da Steam");
                }
            }
        }
    }
}

fn send_callback_html(stream: &mut std::net::TcpStream, lang: AppLanguage, success: bool) {
    let (title, body, accent) = if success {
        match lang {
            AppLanguage::PtBr => (
                "Conectado ao Waitlist!",
                "Sua conta Steam foi autenticada com sucesso. Você já pode fechar esta aba e voltar ao Waitlist.",
                "#beee11",
            ),
            AppLanguage::EsEs => (
                "¡Conectado a Waitlist!",
                "Tu cuenta de Steam se autenticó correctamente. Ya puedes cerrar esta pestaña y volver a Waitlist.",
                "#beee11",
            ),
            AppLanguage::JaJp => (
                "Waitlistに接続しました！",
                "Steamアカウントの認証が完了しました。このタブを閉じてWaitlistに戻ってください。",
                "#beee11",
            ),
            _ => (
                "Connected to Waitlist!",
                "Your Steam account was verified successfully. You can close this tab and return to Waitlist.",
                "#beee11",
            ),
        }
    } else {
        match lang {
            AppLanguage::PtBr => (
                "Falha no login",
                "Não foi possível concluir o login com a Steam. Você pode fechar esta aba e tentar novamente no Waitlist.",
                "#ff6b6b",
            ),
            AppLanguage::EsEs => (
                "Error al iniciar sesión",
                "No se pudo completar el inicio de sesión con Steam. Puedes cerrar esta pestaña e intentarlo de nuevo.",
                "#ff6b6b",
            ),
            AppLanguage::JaJp => (
                "ログインに失敗しました",
                "Steamログインを完了できませんでした。このタブを閉じてWaitlistで再試行してください。",
                "#ff6b6b",
            ),
            _ => (
                "Sign-in failed",
                "Could not complete Steam sign-in. You can close this tab and try again in Waitlist.",
                "#ff6b6b",
            ),
        }
    };

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>Waitlist — Steam</title>
<style>
  body {{ margin:0; font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif; background:#1b2838; color:#c6d4df; display:flex; align-items:center; justify-content:center; height:100vh; }}
  .card {{ background:#16202d; border:1px solid #2a475e; border-top:3px solid {accent}; border-radius:4px; padding:32px 36px; max-width:440px; text-align:center; box-shadow:0 12px 32px rgba(0,0,0,0.45); }}
  h1 {{ margin:0 0 12px; font-size:20px; color:#fff; }}
  p {{ margin:0; font-size:14px; line-height:1.5; color:#c6d4df; }}
</style>
</head>
<body>
  <div class="card">
    <h1>{title}</h1>
    <p>{body}</p>
  </div>
</body>
</html>"#
    );

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct AppUpdateInfo {
    pub version: String,
    pub release_url: String,
    pub download_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseResponse {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseAsset {
    name: String,
    browser_download_url: String,
}

fn parse_semver(raw: &str) -> (u64, u64, u64) {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let mut parts = cleaned
        .split('.')
        .map(|p| p.split('-').next().unwrap_or("0").parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn preferred_asset_suffix() -> &'static str {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "macos-arm64.dmg"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "macos-x64.dmg"
    }
    #[cfg(target_os = "windows")]
    {
        "windows-x64.zip"
    }
    #[cfg(target_os = "linux")]
    {
        "linux-x64.tar.gz"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        ""
    }
}

/// Checks GitHub Releases (`bradovik/steam-waitlist`) for a newer version than `APP_VERSION`.
/// Returns `Ok(Some(info))` if a strictly newer version exists, or `Ok(None)` if up to date.
pub fn check_latest_release() -> Result<Option<AppUpdateInfo>> {
    let agent = http_agent();
    let release: GitHubReleaseResponse = agent
        .get("https://api.github.com/repos/bradovik/steam-waitlist/releases/latest")
        .set("Accept", "application/vnd.github+json")
        .call()
        .context("Falha ao consultar atualizações no GitHub")?
        .into_json()
        .context("Resposta inválida da API de releases do GitHub")?;

    let latest_ver = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();

    if parse_semver(&latest_ver) <= parse_semver(APP_VERSION) {
        return Ok(None);
    }

    let suffix = preferred_asset_suffix();
    let download_url = if !suffix.is_empty() {
        release
            .assets
            .iter()
            .find(|a| a.name.to_lowercase().ends_with(suffix))
            .map(|a| a.browser_download_url.clone())
    } else {
        None
    };

    let notes = release
        .body
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty());

    Ok(Some(AppUpdateInfo {
        version: latest_ver,
        release_url: release.html_url,
        download_url,
        notes,
    }))
}
