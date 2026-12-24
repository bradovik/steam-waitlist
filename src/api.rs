use crate::models::{AppLanguage, PriceInfo};
use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::time::Duration;

const USER_AGENT: &str = "Waitlist/0.1 (Rust; GPUI)";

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
pub fn search_steam_games(query: &str, lang: AppLanguage) -> Result<Vec<SteamSearchResult>> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let encoded = url_encode_query(trimmed);
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l={}&cc={}",
        encoded,
        lang.steam_lang(),
        lang.steam_cc()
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
                        AppLanguage::EnUs | AppLanguage::EnGb => "Free",
                        AppLanguage::EsEs => "Gratis",
                        AppLanguage::JaJp => "無料",
                    }
                    .to_string()
                } else {
                    lang.format_cents(p.final_price)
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
pub fn fetch_steam_app_details(appid: u64, lang: AppLanguage) -> Result<SteamAppDetails> {
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={}&cc={}&l={}",
        appid,
        lang.steam_cc(),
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
            Some(lang.format_cents(po.initial))
        } else {
            Some(po.initial_formatted.clone())
        };
        price.current_formatted = if po.final_formatted.is_empty() {
            Some(lang.format_cents(po.final_price))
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
pub fn fetch_batch_prices(appids: &[u64], lang: AppLanguage) -> Result<HashMap<u64, PriceInfo>> {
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
        lang.steam_cc()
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
                    Some(lang.format_cents(po.initial))
                } else {
                    Some(po.initial_formatted)
                };
                price.current_formatted = if po.final_formatted.is_empty() {
                    Some(lang.format_cents(po.final_price))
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
    #[serde(rename = "cheapestPriceEver")]
    cheapest_price_ever: Option<CheapSharkCheapestEver>,
    cheapest: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CheapSharkDeal {
    #[serde(rename = "retailPrice")]
    retail_price: Option<String>,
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

/// Fetches historical low price from the free CheapShark API
/// (by Steam AppID, then falling back to cleaned title without ™/®/©).
pub fn fetch_historical_low(appid: u64, game_title: Option<&str>) -> Result<Option<HistoricalLowInfo>> {
    let agent = http_agent();
    let search_url = format!(
        "https://www.cheapshark.com/api/1.0/games?steamAppID={}",
        appid
    );

    let mut items: Vec<CheapSharkSearchItem> = agent
        .get(&search_url)
        .call()
        .ok()
        .and_then(|r| r.into_json().ok())
        .unwrap_or_default();

    // Fallback: search by cleaned title (stripping ™ / ® / ©) on CheapShark
    if items.is_empty() {
        if let Some(title) = game_title {
            let cleaned = clean_title_for_search(title);
            if !cleaned.is_empty() {
                let title_url = format!(
                    "https://www.cheapshark.com/api/1.0/games?title={}&exact=1&limit=3",
                    url_encode_query(&cleaned)
                );
                items = agent
                    .get(&title_url)
                    .call()
                    .ok()
                    .and_then(|r| r.into_json().ok())
                    .unwrap_or_default();
            }
        }
    }

    let Some(first) = items.into_iter().next() else {
        return Ok(None);
    };

    if let Some(game_id) = first.game_id {
        let detail_url = format!("https://www.cheapshark.com/api/1.0/games?id={}", game_id);
        if let Ok(resp) = agent.get(&detail_url).call() {
            if let Ok(detail) = resp.into_json::<CheapSharkGameLookup>() {
                if let Some(ever) = detail.cheapest_price_ever {
                    if let Ok(price_usd) = ever.price.parse::<f64>() {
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

                        return Ok(Some(HistoricalLowInfo {
                            price_usd: Some(price_usd),
                            max_discount_percent,
                            date: Some(ever.date),
                        }));
                    }
                }
            }
        }
    }

    if let Some(ever) = first.cheapest_price_ever {
        if let Ok(price_usd) = ever.price.parse::<f64>() {
            return Ok(Some(HistoricalLowInfo {
                price_usd: Some(price_usd),
                max_discount_percent: None,
                date: Some(ever.date),
            }));
        }
    }

    if let Some(cheapest) = first.cheapest {
        if let Ok(price_usd) = cheapest.parse::<f64>() {
            return Ok(Some(HistoricalLowInfo {
                price_usd: Some(price_usd),
                max_discount_percent: None,
                date: None,
            }));
        }
    }

    Ok(None)
}

#[derive(Debug, Deserialize)]
struct ExchangeRateResponse {
    rates: Option<HashMap<String, f64>>,
}

/// Fetches current USD -> local currency exchange rate for the selected language/country.
pub fn fetch_usd_exchange_rate(lang: AppLanguage) -> Option<f64> {
    if lang.currency_code() == "USD" {
        return Some(1.0);
    }
    let agent = http_agent();
    let resp = agent
        .get("https://open.er-api.com/v6/latest/USD")
        .call()
        .ok()?;
    let parsed: ExchangeRateResponse = resp.into_json().ok()?;
    parsed.rates?.get(lang.currency_code()).copied()
}
