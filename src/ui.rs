use crate::api::{self, SteamSearchResult};
use crate::models::{
    AppLanguage, AppState, GameSource, LoadStatus, NotificationMode, OpenLinksIn, PurchaseVerdict,
    StoreCurrency, WishlistGame,
};
use crate::storage::Storage;
use crate::system;
use crate::text_input::TextInputState;
use chrono::Utc;
use directories::UserDirs;
use gpui::{
    canvas, deferred, div, fill, img, point, prelude::*, px, relative, rgb, rgba, svg, Animation,
    AnimationExt, Bounds, ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight,
    KeyDownEvent, Length, MouseButton, ObjectFit, PathPromptOptions, Pixels, ScrollHandle,
    SharedString, Task, TextRun, Window,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

// Authentic Steam Desktop Client / Store Color Palette
const STEAM_TOPBAR: u32 = 0x171a21;
const STEAM_BG: u32 = 0x1b2838;
const STEAM_SUBHEADER: u32 = 0x16202d;
const STEAM_CARD_BG: u32 = 0x16202d;
const STEAM_CARD_HOVER: u32 = 0x1c2a3a;
const STEAM_BORDER: u32 = 0x2a475e;
const STEAM_INPUT_BG: u32 = 0x101822;
const STEAM_BLUE: u32 = 0x66c0f4;
const STEAM_BLUE_BTN: u32 = 0x1a9fff;
const STEAM_BLUE_BTN_HOVER: u32 = 0x38b0ff;
const STEAM_BTN_SEC: u32 = 0x26384a;
const STEAM_BTN_SEC_HOVER: u32 = 0x334d66;
const STEAM_GREEN_BTN: u32 = 0x5c7e10;
const STEAM_GREEN_BTN_HOVER: u32 = 0x6f9913;
const STEAM_SALE_BADGE_BG: u32 = 0x4c6b22;
const STEAM_SALE_LIME: u32 = 0xbeee11;
const STEAM_PRICE_BOX: u32 = 0x101a24;
const STEAM_PRICE_STRIKE: u32 = 0x738895;
const STEAM_PRICE_NORMAL: u32 = 0xacdbf5;
const STEAM_TEXT: u32 = 0xffffff;
const STEAM_TEXT_SEC: u32 = 0xc6d4df;
const STEAM_TEXT_MUTED: u32 = 0x8f98a0;
const STEAM_STAR_GOLD: u32 = 0xf5c518;
const STEAM_TARGET_MINT: u32 = 0x10d996;
const STEAM_DANGER_BG: u32 = 0x5c1f24;
const STEAM_DANGER_HOVER: u32 = 0x7a272e;
const STEAM_DANGER_BORDER: u32 = 0xc93b46;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterMode {
    All,
    Favorites,
    OnSaleOnly,
    NewRecord,
    HistoricalLow,
    DeepDiscount50,
    ExcellentDiscount75,
    ManualOnly,
    FreeOnly,
}

impl FilterMode {
    fn label(&self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (FilterMode::All, AppLanguage::PtBr) => "Todos",
            (FilterMode::All, AppLanguage::EsEs) => "Todos",
            (FilterMode::All, AppLanguage::JaJp) => "すべて",
            (FilterMode::All, _) => "All",

            (FilterMode::Favorites, AppLanguage::PtBr) => "Favoritos",
            (FilterMode::Favorites, AppLanguage::EsEs) => "Favoritos",
            (FilterMode::Favorites, AppLanguage::JaJp) => "お気に入り",
            (FilterMode::Favorites, _) => "Favorites",

            (FilterMode::OnSaleOnly, AppLanguage::PtBr) => "Em promoção",
            (FilterMode::OnSaleOnly, AppLanguage::EsEs) => "En oferta",
            (FilterMode::OnSaleOnly, AppLanguage::JaJp) => "セール中",
            (FilterMode::OnSaleOnly, _) => "On Sale",

            (FilterMode::NewRecord, AppLanguage::PtBr) => "Novo recorde",
            (FilterMode::NewRecord, AppLanguage::EsEs) => "Nuevo récord",
            (FilterMode::NewRecord, AppLanguage::JaJp) => "最安値更新",
            (FilterMode::NewRecord, _) => "New Record",

            (FilterMode::HistoricalLow, AppLanguage::PtBr) => "Melhor preço",
            (FilterMode::HistoricalLow, AppLanguage::EsEs) => "Mejor precio",
            (FilterMode::HistoricalLow, AppLanguage::JaJp) => "最安値",
            (FilterMode::HistoricalLow, _) => "Best Price",

            (FilterMode::DeepDiscount50, AppLanguage::PtBr) => "Desconto ≥ 50%",
            (FilterMode::DeepDiscount50, AppLanguage::EsEs) => "Descuento ≥ 50%",
            (FilterMode::DeepDiscount50, AppLanguage::JaJp) => "50%オフ以上",
            (FilterMode::DeepDiscount50, _) => "50%+ Off",

            (FilterMode::ExcellentDiscount75, AppLanguage::PtBr) => "Desconto ≥ 75%",
            (FilterMode::ExcellentDiscount75, AppLanguage::EsEs) => "Descuento ≥ 75%",
            (FilterMode::ExcellentDiscount75, AppLanguage::JaJp) => "75%オフ以上",
            (FilterMode::ExcellentDiscount75, _) => "75%+ Off",

            (FilterMode::ManualOnly, AppLanguage::PtBr) => "Fora da wishlist",
            (FilterMode::ManualOnly, AppLanguage::EsEs) => "Fuera de la wishlist",
            (FilterMode::ManualOnly, AppLanguage::JaJp) => "ウィッシュリスト外",
            (FilterMode::ManualOnly, _) => "Not on Wishlist",

            (FilterMode::FreeOnly, AppLanguage::PtBr) => "Gratuitos",
            (FilterMode::FreeOnly, AppLanguage::EsEs) => "Gratis",
            (FilterMode::FreeOnly, AppLanguage::JaJp) => "無料",
            (FilterMode::FreeOnly, _) => "Free",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    WishlistOrder,
    NameAsc,
    NameDesc,
    LowestPrice,
    HighestPrice,
    BiggestDiscount,
    BestEverFirst,
}

impl SortMode {
    fn label(&self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (SortMode::WishlistOrder, AppLanguage::PtBr) => "Sua ordem",
            (SortMode::WishlistOrder, AppLanguage::EsEs) => "Tu orden",
            (SortMode::WishlistOrder, AppLanguage::JaJp) => "ウィッシュリスト順",
            (SortMode::WishlistOrder, _) => "Your Order",

            (SortMode::NameAsc, AppLanguage::PtBr) => "Nome (A–Z)",
            (SortMode::NameAsc, AppLanguage::EsEs) => "Nombre (A–Z)",
            (SortMode::NameAsc, AppLanguage::JaJp) => "名前 (A–Z)",
            (SortMode::NameAsc, _) => "Name (A–Z)",

            (SortMode::NameDesc, AppLanguage::PtBr) => "Nome (Z–A)",
            (SortMode::NameDesc, AppLanguage::EsEs) => "Nombre (Z–A)",
            (SortMode::NameDesc, AppLanguage::JaJp) => "名前 (Z–A)",
            (SortMode::NameDesc, _) => "Name (Z–A)",

            (SortMode::LowestPrice, AppLanguage::PtBr) => "Menor preço",
            (SortMode::LowestPrice, AppLanguage::EsEs) => "Menor precio",
            (SortMode::LowestPrice, AppLanguage::JaJp) => "価格が安い順",
            (SortMode::LowestPrice, _) => "Lowest Price",

            (SortMode::HighestPrice, AppLanguage::PtBr) => "Maior preço",
            (SortMode::HighestPrice, AppLanguage::EsEs) => "Mayor precio",
            (SortMode::HighestPrice, AppLanguage::JaJp) => "価格が高い順",
            (SortMode::HighestPrice, _) => "Highest Price",

            (SortMode::BiggestDiscount, AppLanguage::PtBr) => "Maior desconto",
            (SortMode::BiggestDiscount, AppLanguage::EsEs) => "Mayor descuento",
            (SortMode::BiggestDiscount, AppLanguage::JaJp) => "割引率が高い順",
            (SortMode::BiggestDiscount, _) => "Biggest Discount",

            (SortMode::BestEverFirst, AppLanguage::PtBr) => "Melhor preço",
            (SortMode::BestEverFirst, AppLanguage::EsEs) => "Mejor precio",
            (SortMode::BestEverFirst, AppLanguage::JaJp) => "最安値優先",
            (SortMode::BestEverFirst, _) => "Best Price First",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpenMenu {
    None,
    Filter,
    Sort,
    AutoRefresh,
    Language,
    Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePage {
    Waitlist,
    Cart,
    Settings,
}

struct GameFetchResult {
    appid: u64,
    details: Result<api::SteamAppDetails, String>,
    cover_path: Option<PathBuf>,
    historical_low: Option<api::CheapSharkLookup>,
}

fn marquee_epoch() -> &'static Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now)
}

/// Spotify-style smooth ping-pong marquee text with edge fade shadows on hidden sides.
/// Only animates when the shaped text actually overflows its available width;
/// when it fits, it renders statically with zero animation overhead.
fn marquee_text(
    text: impl Into<SharedString>,
    font_size: Pixels,
    line_height: Pixels,
    weight: FontWeight,
    color_hex: u32,
    fade_bg_hex: u32,
) -> impl IntoElement {
    let text: SharedString = text.into();

    div()
        .w_full()
        .min_w_0()
        .h(line_height)
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, window: &mut Window, _cx| {
                    let style = window.text_style();
                    let mut font = style.font();
                    font.weight = weight;
                    let run = TextRun {
                        len: text.len(),
                        font,
                        color: rgb(color_hex).into(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped = window
                        .text_system()
                        .shape_line(text.clone(), font_size, &[run], None);
                    (shaped, bounds.size.width)
                },
                move |bounds, (shaped, avail_w), window: &mut Window, cx| {
                    let overflow_f32: f32 = (shaped.width - avail_w).into();
                    let y_offset = ((bounds.size.height - line_height) / 2.0).max(px(0.0));
                    let max_scroll = overflow_f32 + 4.0;

                    let offset_f32 = if overflow_f32 > 1.5 {
                        window.request_animation_frame();
                        let pause_start = 2.0_f32;
                        let pause_end = 1.8_f32;
                        let scroll_dur = (overflow_f32 / 28.0).clamp(1.2, 12.0);
                        let cycle = pause_start + scroll_dur + pause_end + scroll_dur;
                        let t = marquee_epoch().elapsed().as_secs_f32() % cycle;

                        let progress = if t < pause_start {
                            0.0
                        } else if t < pause_start + scroll_dur {
                            let u = (t - pause_start) / scroll_dur;
                            // Smooth sine ease-in-out
                            0.5 - 0.5 * (u * std::f32::consts::PI).cos()
                        } else if t < pause_start + scroll_dur + pause_end {
                            1.0
                        } else {
                            let u = (t - pause_start - scroll_dur - pause_end) / scroll_dur;
                            0.5 + 0.5 * (u * std::f32::consts::PI).cos()
                        };
                        max_scroll * progress
                    } else {
                        0.0
                    };

                    let origin = point(bounds.left() - px(offset_f32), bounds.top() + y_offset);
                    let _ = shaped.paint(origin, line_height, window, cx);

                    // Paint Spotify-style gradient fade shadows over the hidden edges
                    if overflow_f32 > 1.5 {
                        let steps: usize = 9;
                        let step_w: f32 = 2.2;
                        let fade_w = steps as f32 * step_w;

                        // Right edge fade (when text is still hidden to the right)
                        let right_strength =
                            ((max_scroll - offset_f32) / 10.0).clamp(0.0, 1.0);
                        if right_strength > 0.02 {
                            for i in 0..steps {
                                let frac = (i as f32 + 1.0) / steps as f32;
                                let alpha = ((frac * frac) * 255.0 * right_strength)
                                    .round()
                                    .clamp(0.0, 255.0) as u32;
                                let x0 = bounds.right() - px(fade_w) + px(i as f32 * step_w);
                                let strip = Bounds::from_corners(
                                    point(x0, bounds.top()),
                                    point(x0 + px(step_w + 0.5), bounds.bottom()),
                                );
                                window.paint_quad(fill(strip, rgba((fade_bg_hex << 8) | alpha)));
                            }
                        }

                        // Left edge fade (when text has scrolled past the left edge)
                        let left_strength = (offset_f32 / 10.0).clamp(0.0, 1.0);
                        if left_strength > 0.02 {
                            for i in 0..steps {
                                let frac = 1.0 - (i as f32 / steps as f32);
                                let alpha = ((frac * frac) * 255.0 * left_strength)
                                    .round()
                                    .clamp(0.0, 255.0) as u32;
                                let x0 = bounds.left() + px(i as f32 * step_w);
                                let strip = Bounds::from_corners(
                                    point(x0, bounds.top()),
                                    point(x0 + px(step_w + 0.5), bounds.bottom()),
                                );
                                window.paint_quad(fill(strip, rgba((fade_bg_hex << 8) | alpha)));
                            }
                        }
                    }
                },
            )
            .w_full()
            .h_full(),
        )
}

fn shimmer_block(
    id: impl Into<ElementId>,
    width: Length,
    height: Pixels,
    rounded: bool,
) -> impl IntoElement {
    div()
        .w(width)
        .h(height)
        .when(rounded, |el| el)
        .bg(rgb(0x233345))
        .relative()
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(relative(0.55))
                .flex()
                .flex_row()
                .child(div().flex_1().h_full().bg(rgba(0x66c0f414)))
                .child(div().flex_1().h_full().bg(rgba(0xc6d4df2e)))
                .child(div().flex_1().h_full().bg(rgba(0x66c0f414)))
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(1350)).repeat(),
                    |el, delta| el.left(relative(-0.55 + delta * 1.65)),
                ),
        )
}

/// Parses an ATM-masked currency string (e.g. "R$ 100,00" or "¥3,000") into cents.
fn parse_price_to_cents(input: &str, currency: StoreCurrency) -> Option<u64> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    let raw = digits.parse::<u64>().ok()?;
    if raw == 0 {
        return None;
    }
    if currency.has_decimals() {
        Some(raw)
    } else {
        Some(raw.saturating_mul(100))
    }
}

/// Formats raw ASCII digits typed by the user into an ATM-style currency mask
/// (e.g. typing "1" -> "R$ 0,01", "10000" -> "R$ 100,00").
fn format_atm_currency_input(raw: &str, currency: StoreCurrency) -> String {
    let digits: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(10)
        .collect();
    let val = digits.parse::<u64>().unwrap_or(0);
    if val == 0 {
        return String::new();
    }
    let cents = if currency.has_decimals() {
        val
    } else {
        val.saturating_mul(100)
    };
    currency.format_cents(cents)
}

fn default_dialog_dir() -> PathBuf {
    UserDirs::new()
        .and_then(|dirs| dirs.download_dir().map(|p| p.to_path_buf()))
        .or_else(|| UserDirs::new().map(|dirs| dirs.home_dir().to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn format_interval_short(minutes: u64) -> &'static str {
    match minutes {
        0 => "Off",
        5 => "5m",
        10 => "10m",
        30 => "30m",
        60 => "1h",
        _ => "10m",
    }
}

pub struct WishlistApp {
    storage: Storage,
    state: AppState,
    // Toolbar input: instant local search/filter inside the user's Waitlist
    list_filter_input: TextInputState,
    // Toolbar input: optional max budget filter (e.g. "100" -> show games <= R$ 100)
    budget_input: TextInputState,
    // Steam Sale Planner: user-selected games to sum total cost & savings
    planned_appids: HashSet<u64>,
    // Visual-only "already bought" strikethrough/dim toggle inside the Cart page
    checked_cart_appids: HashSet<u64>,
    active_page: ActivePage,
    // Modal input: live Steam Store search to add or remove games
    steam_search_input: TextInputState,
    search_results: Vec<SteamSearchResult>,
    is_searching: bool,
    search_task: Option<Task<()>>,
    steam_input: TextInputState,
    show_add_game_modal: bool,
    show_steam_modal: bool,
    show_clear_modal: bool,
    show_welcome_modal: bool,
    show_update_modal: bool,
    detail_modal_appid: Option<u64>,
    chart_hover_x: Option<f32>,
    chart_plot_bounds: Arc<std::sync::Mutex<(f32, f32)>>,
    main_scroll: ScrollHandle,
    vscroll_drag: Option<(f32, f32)>,
    is_checking_updates: bool,
    available_update: Option<api::AppUpdateInfo>,
    update_check_feedback: Option<String>,
    pending_remove_game: Option<(u64, String)>,
    filter: FilterMode,
    sort: SortMode,
    open_menu: OpenMenu,
    is_syncing: bool,
    pending_record_appids: HashSet<u64>,
    status_message: Option<String>,
    rate_limit_notice: Option<String>,
    error_message: Option<String>,
    progress_done: usize,
    progress_total: usize,
    sync_task: Option<Task<()>>,
    auto_refresh_task: Option<Task<()>>,
    is_steam_login_waiting: bool,
    is_linking_steam: bool,
    is_profile_loading: bool,
    confirm_unlink_steam: bool,
    steam_login_cancel: Option<Arc<AtomicBool>>,
    steam_login_task: Option<Task<()>>,
}

impl Focusable for WishlistApp {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.list_filter_input.focus.clone()
    }
}

impl WishlistApp {
    pub fn new(storage: Storage, cx: &mut Context<Self>) -> Self {
        let state = storage.load_state();
        let steam_id = state.steam_id.clone();
        let has_pending = state
            .games
            .iter()
            .any(|g| matches!(g.status, LoadStatus::Pending) || g.cover_path.is_none());

        let show_welcome_modal = !state.has_seen_welcome;

        let mut app = Self {
            storage,
            state,
            list_filter_input: TextInputState::new(String::new(), cx.focus_handle()),
            budget_input: TextInputState::new(String::new(), cx.focus_handle()),
            planned_appids: HashSet::new(),
            checked_cart_appids: HashSet::new(),
            active_page: ActivePage::Waitlist,
            steam_search_input: TextInputState::new(String::new(), cx.focus_handle()),
            search_results: Vec::new(),
            is_searching: false,
            search_task: None,
            steam_input: TextInputState::new(steam_id, cx.focus_handle()),
            show_add_game_modal: false,
            show_steam_modal: false,
            show_clear_modal: false,
            show_welcome_modal,
            show_update_modal: false,
            detail_modal_appid: None,
            chart_hover_x: None,
            chart_plot_bounds: Arc::new(std::sync::Mutex::new((0.0, 0.0))),
            main_scroll: ScrollHandle::new(),
            vscroll_drag: None,
            is_checking_updates: false,
            available_update: None,
            update_check_feedback: None,
            pending_remove_game: None,
            filter: FilterMode::All,
            sort: SortMode::WishlistOrder,
            open_menu: OpenMenu::None,
            is_syncing: false,
            pending_record_appids: HashSet::new(),
            status_message: None,
            rate_limit_notice: None,
            error_message: None,
            progress_done: 0,
            progress_total: 0,
            sync_task: None,
            auto_refresh_task: None,
            is_steam_login_waiting: false,
            is_linking_steam: false,
            is_profile_loading: false,
            confirm_unlink_steam: false,
            steam_login_cancel: None,
            steam_login_task: None,
        };

        if has_pending && !app.state.games.is_empty() {
            app.resume_pending_games(cx);
        }

        if !app.state.steam_id.is_empty()
            && (app.state.steam_persona_name.is_none() || app.state.steam_avatar_path.is_none())
        {
            app.fetch_steam_profile_async(cx);
        }

        if app.state.auto_check_updates {
            app.check_for_updates(false, cx);
        }

        app.restart_auto_refresh_timer(cx);
        app
    }

    fn lang(&self) -> AppLanguage {
        self.state.language
    }

    pub fn trigger_background_refresh(&mut self, cx: &mut Context<Self>) {
        if !self.is_syncing {
            self.refresh_prices_fast(true, cx);
        }
    }

    pub fn hide_dock_icon_on_close(&self) -> bool {
        self.state.hide_dock_icon_on_close
    }

    fn persist_state(&self) {
        if let Err(err) = self.storage.save_state(&self.state) {
            eprintln!("Erro ao salvar estado no disco: {:#}", err);
        }
    }

    fn restart_auto_refresh_timer(&mut self, cx: &mut Context<Self>) {
        self.auto_refresh_task = None;
        let minutes = self.state.auto_refresh_minutes;
        if minutes == 0 {
            return;
        }

        self.auto_refresh_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(minutes * 60))
                    .await;

                let should_continue = this.update(&mut *cx, |app, cx| {
                    if !app.is_syncing
                        && (!app.state.games.is_empty() || !app.state.steam_id.is_empty())
                    {
                        app.refresh_prices_fast(true, cx);
                    }
                });
                if should_continue.is_err() {
                    break;
                }
            }
        }));
    }

    fn set_auto_refresh_minutes(&mut self, minutes: u64, cx: &mut Context<Self>) {
        self.state.auto_refresh_minutes = minutes;
        self.open_menu = OpenMenu::None;
        self.persist_state();
        self.restart_auto_refresh_timer(cx);
        self.status_message = Some(match (self.lang(), minutes) {
            (AppLanguage::PtBr, 0) => "Auto-atualização desativada.".to_string(),
            (AppLanguage::PtBr, 60) => "Auto-atualização: a cada 1 hora.".to_string(),
            (AppLanguage::PtBr, m) => format!("Auto-atualização: a cada {} min.", m),
            (AppLanguage::EsEs, 0) => "Auto-actualización desactivada.".to_string(),
            (AppLanguage::EsEs, 60) => "Auto-actualización: cada 1 hora.".to_string(),
            (AppLanguage::EsEs, m) => format!("Auto-actualización: cada {} min.", m),
            (AppLanguage::JaJp, 0) => "自動更新: オフ".to_string(),
            (AppLanguage::JaJp, 60) => "自動更新: 1時間ごと".to_string(),
            (AppLanguage::JaJp, m) => format!("自動更新: {}分ごと", m),
            (_, 0) => "Auto-refresh disabled.".to_string(),
            (_, 60) => "Auto-refresh: every 1 hour.".to_string(),
            (_, m) => format!("Auto-refresh: every {} min.", m),
        });
        cx.notify();
    }

    fn set_language(&mut self, lang: AppLanguage, cx: &mut Context<Self>) {
        if self.state.language == lang {
            self.open_menu = OpenMenu::None;
            cx.notify();
            return;
        }

        self.state.language = lang;
        self.open_menu = OpenMenu::None;
        self.persist_state();
        self.status_message = Some(lang.label().to_string());
        cx.notify();
    }

    fn currency(&self) -> StoreCurrency {
        self.state.currency
    }

    fn set_currency(&mut self, currency: StoreCurrency, cx: &mut Context<Self>) {
        if self.state.currency == currency {
            self.open_menu = OpenMenu::None;
            cx.notify();
            return;
        }

        let prev_cents = parse_price_to_cents(&self.budget_input.value, self.state.currency);
        self.state.currency = currency;
        if let Some(c) = prev_cents {
            self.budget_input.set_value(currency.format_cents(c));
        }
        self.open_menu = OpenMenu::None;
        self.search_results.clear();
        self.persist_state();

        if !self.state.games.is_empty() {
            self.refresh_prices_fast(false, cx);
        } else {
            self.status_message = Some(format!("{} {}", currency.flag(), currency.code()));
            cx.notify();
        }
    }

    // --- Settings Modal (Notifications, Launch at Login) ---

    fn on_open_welcome_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.show_welcome_modal = true;
        cx.notify();
    }

    fn on_close_welcome_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_welcome_modal = false;
        if !self.state.has_seen_welcome {
            self.state.has_seen_welcome = true;
            self.persist_state();
        }
        cx.notify();
    }

    fn on_open_settings_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.active_page = if self.active_page == ActivePage::Settings {
            ActivePage::Waitlist
        } else {
            ActivePage::Settings
        };
        cx.notify();
    }

    fn on_close_settings_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_page = ActivePage::Waitlist;
        cx.notify();
    }

    fn set_notification_mode(&mut self, mode: NotificationMode, cx: &mut Context<Self>) {
        self.state.notification_mode = mode;
        if mode != NotificationMode::Off {
            system::request_notification_permission();
        }
        self.persist_state();
        cx.notify();
    }

    fn set_open_links_in(&mut self, mode: OpenLinksIn, cx: &mut Context<Self>) {
        self.state.open_links_in = mode;
        self.persist_state();
        cx.notify();
    }

    fn toggle_launch_at_login(&mut self, cx: &mut Context<Self>) {
        let next = !self.state.launch_at_login;
        match system::set_launch_at_login(next) {
            Ok(()) => {
                self.state.launch_at_login = next;
                self.error_message = None;
                self.persist_state();
            }
            Err(err) => {
                self.error_message = Some(err.to_string());
            }
        }
        cx.notify();
    }

    fn toggle_hide_dock_icon_on_close(&mut self, cx: &mut Context<Self>) {
        self.state.hide_dock_icon_on_close = !self.state.hide_dock_icon_on_close;
        self.persist_state();
        cx.notify();
    }

    fn toggle_auto_check_updates(&mut self, cx: &mut Context<Self>) {
        self.state.auto_check_updates = !self.state.auto_check_updates;
        self.persist_state();
        cx.notify();
    }

    fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.is_checking_updates {
            return;
        }
        self.is_checking_updates = true;
        if manual {
            self.update_check_feedback = None;
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { api::check_latest_release() })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                app.is_checking_updates = false;
                let lang = app.lang();
                match res {
                    Ok(Some(info)) => {
                        let already_dismissed = app
                            .state
                            .dismissed_update_version
                            .as_deref()
                            == Some(info.version.as_str());
                        app.available_update = Some(info);
                        app.update_check_feedback = None;
                        if manual || !already_dismissed {
                            app.show_update_modal = true;
                        }
                    }
                    Ok(None) => {
                        app.available_update = None;
                        if manual {
                            app.update_check_feedback = Some(match lang {
                                AppLanguage::PtBr => {
                                    format!("Você já está na versão mais recente (v{}).", api::APP_VERSION)
                                }
                                AppLanguage::EsEs => {
                                    format!("Ya tienes la última versión (v{}).", api::APP_VERSION)
                                }
                                AppLanguage::JaJp => {
                                    format!("最新バージョン（v{}）をご利用中です。", api::APP_VERSION)
                                }
                                _ => format!("You're up to date (v{}).", api::APP_VERSION),
                            });
                        }
                    }
                    Err(_) => {
                        if manual {
                            app.update_check_feedback = Some(match lang {
                                AppLanguage::PtBr => {
                                    "Não foi possível verificar atualizações agora.".to_string()
                                }
                                AppLanguage::EsEs => {
                                    "No se pudo comprobar actualizaciones ahora.".to_string()
                                }
                                AppLanguage::JaJp => {
                                    "現在アップデートを確認できませんでした。".to_string()
                                }
                                _ => "Could not check for updates right now.".to_string(),
                            });
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn on_dismiss_update_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_update_modal = false;
        if let Some(ref upd) = self.available_update {
            self.state.dismissed_update_version = Some(upd.version.clone());
            self.persist_state();
        }
        cx.notify();
    }

    fn on_install_update_click(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ref upd) = self.available_update {
            let target = upd
                .download_url
                .as_deref()
                .unwrap_or(upd.release_url.as_str());
            cx.open_url(target);
        }
        self.show_update_modal = false;
        cx.notify();
    }

    // --- Local Waitlist Search Input (toolbar) ---

    fn on_list_filter_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_page != ActivePage::Waitlist
            || self.show_clear_modal
            || self.show_steam_modal
            || self.show_add_game_modal
            || self.show_welcome_modal
            || self.show_update_modal
            || self.detail_modal_appid.is_some()
        {
            return;
        }

        if event.keystroke.key == "escape" {
            if self.list_filter_input.has_selection() {
                self.list_filter_input.clear_selection();
            } else {
                self.list_filter_input.clear();
            }
            cx.notify();
            return;
        }

        let (changed, handled) = self.list_filter_input.handle_key(event, cx);
        if changed || handled {
            cx.notify();
        }
    }

    fn on_budget_input_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_page != ActivePage::Waitlist
            || self.show_clear_modal
            || self.show_steam_modal
            || self.show_add_game_modal
            || self.show_welcome_modal
            || self.show_update_modal
            || self.detail_modal_appid.is_some()
        {
            return;
        }

        if event.keystroke.key == "escape" {
            if self.budget_input.has_selection() {
                self.budget_input.clear_selection();
            } else {
                self.budget_input.clear();
            }
            cx.notify();
            return;
        }

        let currency = self.currency();
        let key = event.keystroke.key.as_str();

        if key == "backspace" || key == "delete" {
            let mut digits: String = self
                .budget_input
                .value
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect();
            if self.budget_input.has_selection() {
                digits.clear();
            } else {
                digits.pop();
            }
            let formatted = format_atm_currency_input(&digits, currency);
            self.budget_input.set_value(formatted);
            cx.notify();
            return;
        }

        // Only accept digits (or paste/shortcuts like Cmd+A / Cmd+C / Cmd+V)
        if let Some(ref ch) = event.keystroke.key_char {
            if !event.keystroke.modifiers.platform && !event.keystroke.modifiers.control {
                let new_digits: String = ch.chars().filter(|c| c.is_ascii_digit()).collect();
                if new_digits.is_empty() {
                    return;
                }
                let mut digits: String = if self.budget_input.has_selection() {
                    String::new()
                } else {
                    self.budget_input
                        .value
                        .chars()
                        .filter(|c| c.is_ascii_digit())
                        .collect()
                };
                digits.push_str(&new_digits);
                let formatted = format_atm_currency_input(&digits, currency);
                self.budget_input.set_value(formatted);
                cx.notify();
                return;
            }
        }

        let (changed, handled) = self.budget_input.handle_key(event, cx);
        if changed {
            let formatted = format_atm_currency_input(&self.budget_input.value, currency);
            self.budget_input.set_value(formatted);
        }
        if changed || handled {
            cx.notify();
        }
    }

    fn toggle_planned_game(&mut self, appid: u64, cx: &mut Context<Self>) {
        if self.planned_appids.remove(&appid) {
            self.checked_cart_appids.remove(&appid);
        } else {
            self.planned_appids.insert(appid);
        }
        cx.notify();
    }

    fn toggle_cart_checked(&mut self, appid: u64, cx: &mut Context<Self>) {
        if !self.checked_cart_appids.remove(&appid) {
            self.checked_cart_appids.insert(appid);
        }
        cx.notify();
    }

    fn clear_planned_games(&mut self, cx: &mut Context<Self>) {
        self.planned_appids.clear();
        self.checked_cart_appids.clear();
        cx.notify();
    }

    fn open_game_in_steam(&self, appid: u64, cx: &mut Context<Self>) {
        let url = match self.state.open_links_in {
            OpenLinksIn::SteamClient => format!("steam://store/{}", appid),
            OpenLinksIn::Browser => format!("https://store.steampowered.com/app/{}/", appid),
        };
        cx.open_url(&url);
    }

    fn open_detail_modal(&mut self, appid: u64, cx: &mut Context<Self>) {
        self.open_menu = OpenMenu::None;
        self.chart_hover_x = None;
        self.detail_modal_appid = Some(appid);
        cx.notify();
    }

    fn on_close_detail_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.detail_modal_appid = None;
        self.chart_hover_x = None;
        cx.notify();
    }

    /// Visible, clickable & draggable vertical scrollbar paired with `self.main_scroll`.
    fn render_vertical_scrollbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let max_y: f32 = self.main_scroll.max_offset().height.into();
        let bounds = self.main_scroll.bounds();
        let view_h: f32 = bounds.size.height.into();

        if max_y <= 1.0 || view_h <= 20.0 {
            return div().w(px(0.0)).into_any_element();
        }

        let total_h = view_h + max_y;
        let track_h = (view_h - 8.0).max(20.0);
        let thumb_h = ((view_h / total_h) * track_h).clamp(32.0, track_h);
        let scroll_y: f32 = (-f32::from(self.main_scroll.offset().y)).clamp(0.0, max_y);
        let travel = (track_h - thumb_h).max(1.0);
        let thumb_top = (scroll_y / max_y) * travel;
        let is_dragging = self.vscroll_drag.is_some();

        div()
            .id("main-v-scrollbar")
            .w(px(12.0))
            .h_full()
            .flex_shrink_0()
            .py(px(4.0))
            .px(px(2.0))
            .bg(rgb(0x131d29))
            .border_l_1()
            .border_color(rgb(0x1f2f40))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, _w, cx| {
                    cx.stop_propagation();
                    let mouse_y: f32 = ev.position.y.into();
                    let cur_bounds = this.main_scroll.bounds();
                    let cur_max_y: f32 = this.main_scroll.max_offset().height.into();
                    let cur_view_h: f32 = cur_bounds.size.height.into();
                    if cur_max_y <= 1.0 || cur_view_h <= 20.0 {
                        return;
                    }
                    let track_top: f32 = f32::from(cur_bounds.top()) + 4.0;
                    let t_h = (cur_view_h - 8.0).max(20.0);
                    let th_h = ((cur_view_h / (cur_view_h + cur_max_y)) * t_h).clamp(32.0, t_h);
                    let trv = (t_h - th_h).max(1.0);
                    let cur_y = (-f32::from(this.main_scroll.offset().y)).clamp(0.0, cur_max_y);
                    let cur_thumb_top = track_top + (cur_y / cur_max_y) * trv;

                    let target_y = if mouse_y >= cur_thumb_top && mouse_y <= cur_thumb_top + th_h {
                        cur_y
                    } else {
                        let rel = ((mouse_y - track_top - th_h * 0.5) / trv).clamp(0.0, 1.0);
                        let next = rel * cur_max_y;
                        let cur_off = this.main_scroll.offset();
                        this.main_scroll.set_offset(point(cur_off.x, px(-next)));
                        next
                    };
                    this.vscroll_drag = Some((mouse_y, target_y));
                    cx.notify();
                }),
            )
            .child(
                div().relative().w_full().h_full().child(
                    div()
                        .absolute()
                        .top(px(thumb_top))
                        .left_0()
                        .right_0()
                        .h(px(thumb_h))
                        .rounded_full()
                        .bg(if is_dragging {
                            rgb(STEAM_BLUE)
                        } else {
                            rgb(0x3a5670)
                        })
                        .hover(|s| s.bg(rgb(STEAM_BLUE))),
                ),
            )
            .into_any_element()
    }

    /// Authentic Steam Store price block colored by deal status:
    /// - New Record: gold badge (`#6b5310` / `#f5c518`)
    /// - Best Price: Steam blue badge (`#1b4d7a` / `#66c0f4`)
    /// - Regular Sale: classic Steam green (`#4c6b22` / `#beee11`)
    fn render_steam_price_box(
        game: &WishlistGame,
        lang: AppLanguage,
        currency: StoreCurrency,
        usd_rate: Option<f64>,
    ) -> impl IntoElement {
        let on_sale = game.price.is_on_sale();
        let base_price = game.price.display_base_price(lang, currency);
        let current_price = game.price.display_current_price(lang, currency);
        let is_new_record = game.price.is_new_historical_record(usd_rate);
        let is_best_ever = game.price.is_at_historical_low(usd_rate);

        let (badge_bg, badge_fg) = if is_new_record {
            (rgb(0x6b5310), rgb(STEAM_STAR_GOLD))
        } else if is_best_ever {
            (rgb(0x1b4d7a), rgb(STEAM_BLUE))
        } else {
            (rgb(STEAM_SALE_BADGE_BG), rgb(STEAM_SALE_LIME))
        };

        if on_sale {
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .p(px(2.0))
                .bg(rgb(STEAM_PRICE_BOX))
                .child(
                    div()
                        .h(px(34.0))
                        .px(px(9.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(badge_bg)
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(badge_fg)
                        .child(format!("-{}%", game.price.discount_percent)),
                )
                .child(
                    div()
                        .h(px(34.0))
                        .px(px(10.0))
                        .bg(rgb(STEAM_PRICE_BOX))
                        .flex()
                        .flex_col()
                        .items_end()
                        .justify_center()
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(STEAM_PRICE_STRIKE))
                                .line_through()
                                .child(base_price),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(rgb(STEAM_TEXT))
                                .child(current_price),
                        ),
                )
        } else {
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .p(px(2.0))
                .bg(rgb(STEAM_PRICE_BOX))
                .child(
                    div()
                        .h(px(34.0))
                        .px(px(11.0))
                        .bg(rgb(STEAM_PRICE_BOX))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(rgb(STEAM_TEXT))
                        .child(current_price),
                )
        }
    }

    // --- Add/Remove Game Modal (Steam Store live search) ---

    fn on_open_add_game_modal(
        &mut self,
        _event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.show_add_game_modal = true;
        window.focus(&self.steam_search_input.focus);
        cx.notify();
    }

    fn on_close_add_game_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_add_game_modal = false;
        cx.notify();
    }

    fn schedule_steam_search(&mut self, immediate: bool, cx: &mut Context<Self>) {
        let query = self.steam_search_input.value.trim().to_string();
        if query.len() < 2 {
            self.search_task = None;
            self.search_results.clear();
            self.is_searching = false;
            cx.notify();
            return;
        }

        let lang = self.lang();
        let currency = self.currency();
        self.is_searching = true;
        cx.notify();

        self.search_task = Some(cx.spawn(async move |this, cx| {
            if !immediate {
                cx.background_executor()
                    .timer(Duration::from_millis(320))
                    .await;
            }

            let q = query.clone();
            let res = cx
                .background_executor()
                .spawn(async move { api::search_steam_games(&q, lang, currency) })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                if app.steam_search_input.value.trim() != query {
                    return;
                }
                app.is_searching = false;
                match res {
                    Ok(items) => {
                        app.search_results = items;
                    }
                    Err(err) => {
                        app.search_results.clear();
                        app.error_message = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        }));
    }

    fn on_steam_search_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.keystroke.key.as_str() {
            "enter" => {
                self.schedule_steam_search(true, cx);
                return;
            }
            "escape" => {
                if self.steam_search_input.has_selection() {
                    self.steam_search_input.clear_selection();
                } else {
                    self.show_add_game_modal = false;
                }
                cx.notify();
                return;
            }
            _ => {}
        }

        let (changed, handled) = self.steam_search_input.handle_key(event, cx);
        if changed {
            self.error_message = None;
            self.schedule_steam_search(false, cx);
        } else if handled {
            cx.notify();
        }
    }

    fn add_single_game(&mut self, result: SteamSearchResult, cx: &mut Context<Self>) {
        if self.state.games.iter().any(|g| g.appid == result.appid) {
            self.status_message = Some(format!("\"{}\" já está na Waitlist.", result.name));
            cx.notify();
            return;
        }

        let lang = self.lang();
        let currency = self.currency();
        let mut game =
            WishlistGame::new_pending(result.appid, 0, Utc::now().timestamp(), GameSource::Manual);
        game.name = Some(result.name.clone());
        self.state.games.insert(0, game);
        self.error_message = None;
        self.status_message = Some(format!("+ \"{}\"", result.name));
        self.persist_state();

        let storage = self.storage.clone();
        let appid = result.appid;
        let fallback_title = result.name.clone();
        let need_rate = self.state.usd_to_brl.is_none();

        cx.spawn(async move |this, cx| {
            // Step 1 (Steam only — fast): load game details, cover, and current Steam price first
            let step1 = cx
                .background_executor()
                .spawn(async move {
                    let rate = if need_rate {
                        api::fetch_usd_exchange_rate(currency)
                    } else {
                        None
                    };
                    let details = api::fetch_steam_app_details(appid, lang, currency)
                        .map_err(|e| e.to_string());
                    let mut cover_path = None;
                    let mut title_for_hist = fallback_title;
                    let mut is_paid = false;
                    if let Ok(ref det) = details {
                        title_for_hist = det.name.clone();
                        is_paid = !det.price.is_free && det.price.base_cents.is_some();
                        if let Some(ref url) = det.header_image {
                            if let Ok(bytes) = api::download_cover_image(url) {
                                if let Ok(saved) = storage.save_cover(appid, &bytes) {
                                    cover_path = Some(saved);
                                }
                            }
                        }
                    }
                    (
                        rate,
                        title_for_hist,
                        is_paid,
                        GameFetchResult {
                            appid,
                            details,
                            cover_path,
                            historical_low: None,
                        },
                    )
                })
                .await;

            let (usd_rate, title_for_hist, is_paid, fetch_res) = step1;

            let should_fetch_hist = match this.update(&mut *cx, |app, cx| {
                if let Some(rate) = usd_rate {
                    app.state.usd_to_brl = Some(rate);
                }
                Self::apply_game_fetch_result(app, fetch_res);
                if is_paid {
                    app.pending_record_appids.insert(appid);
                }
                app.state.last_updated_at = Some(Utc::now());
                app.persist_state();
                cx.notify();
                is_paid
            }) {
                Ok(v) => v,
                Err(_) => return,
            };

            if !should_fetch_hist {
                return;
            }

            // Step 2 (CheapShark): fetch historical low independently so the card is already visible
            let hist_lookup = cx
                .background_executor()
                .spawn(async move { api::fetch_historical_low(appid, Some(&title_for_hist)) })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                app.pending_record_appids.remove(&appid);
                if let Some(game) = app.state.games.iter_mut().find(|g| g.appid == appid) {
                    match hist_lookup {
                        api::CheapSharkLookup::Found(hist) => {
                            game.price.historical_low_usd =
                                hist.price_usd.or(game.price.historical_low_usd);
                            game.price.historical_max_discount = hist
                                .max_discount_percent
                                .or(game.price.historical_max_discount);
                            game.price.historical_low_date =
                                hist.date.or(game.price.historical_low_date);
                            game.price.best_external_store = hist.best_external_store;
                            game.price.best_external_price_usd = hist.best_external_price_usd;
                            game.price.best_external_deal_id = hist.best_external_deal_id;
                            game.price.historical_checked_at = Some(Utc::now());
                        }
                        api::CheapSharkLookup::NotFound => {
                            game.price.historical_checked_at = Some(Utc::now());
                        }
                        api::CheapSharkLookup::RateLimited => {
                            app.rate_limit_notice =
                                Some(Self::cheapshark_rate_limit_notice(app.lang()));
                        }
                        api::CheapSharkLookup::Error => {}
                    }
                    app.persist_state();
                }
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    fn toggle_favorite(&mut self, appid: u64, cx: &mut Context<Self>) {
        if let Some(game) = self.state.games.iter_mut().find(|g| g.appid == appid) {
            game.is_favorite = !game.is_favorite;
            self.persist_state();
            cx.notify();
        }
    }

    fn remove_single_game(&mut self, appid: u64, cx: &mut Context<Self>) {
        // If this game belongs to a synced Steam wishlist, ask for confirmation first
        // because removing it will disable automatic Steam account sync!
        if !self.state.steam_id.is_empty() {
            if let Some(game) = self.state.games.iter().find(|g| g.appid == appid) {
                if game.source == GameSource::SteamWishlist {
                    self.pending_remove_game = Some((appid, game.display_name()));
                    self.open_menu = OpenMenu::None;
                    cx.notify();
                    return;
                }
            }
        }

        self.state.games.retain(|g| g.appid != appid);
        self.planned_appids.remove(&appid);
        self.persist_state();
        cx.notify();
    }

    fn on_cancel_remove_synced(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pending_remove_game = None;
        cx.notify();
    }

    fn on_confirm_remove_synced(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((appid, name)) = self.pending_remove_game.take() {
            self.state.games.retain(|g| g.appid != appid);
            self.state.steam_id.clear();
            self.state.steam_persona_name = None;
            self.state.steam_avatar_path = None;
            self.steam_input.clear();
            self.status_message = Some(match self.lang() {
                AppLanguage::PtBr => format!(
                    "\"{}\" removido e sincronização com a Steam desvinculada.",
                    name
                ),
                AppLanguage::EsEs => format!(
                    "\"{}\" eliminado y sincronización de Steam desvinculada.",
                    name
                ),
                AppLanguage::JaJp => {
                    format!("「{}」を削除し、Steam同期を解除しました。", name)
                }
                _ => format!("\"{}\" removed and Steam account sync unlinked.", name),
            });
            self.persist_state();
            cx.notify();
        }
    }

    // --- Steam Account Sync Modal ---

    fn on_open_steam_modal(
        &mut self,
        _event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.confirm_unlink_steam = false;
        self.steam_input.set_value(self.state.steam_id.clone());
        self.show_steam_modal = true;
        window.focus(&self.steam_input.focus);
        cx.notify();
    }

    fn cancel_steam_openid_login(&mut self) {
        if let Some(flag) = self.steam_login_cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.steam_login_task = None;
        self.is_steam_login_waiting = false;
    }

    fn fetch_steam_profile_async(&mut self, cx: &mut Context<Self>) {
        let steam_id = self.state.steam_id.trim().to_string();
        if steam_id.is_empty() {
            return;
        }
        self.is_profile_loading = true;
        let storage = self.storage.clone();
        cx.spawn(async move |this, cx| {
            let sid_bg = steam_id.clone();
            let fetched = cx
                .background_executor()
                .spawn(async move {
                    let profile = api::fetch_steam_profile(&sid_bg)?;
                    let avatar_path = profile.avatar_url.as_deref().and_then(|url| {
                        let bytes = api::download_cover_image(url).ok()?;
                        storage.save_avatar(&sid_bg, &bytes).ok()
                    });
                    Some((profile.persona_name, avatar_path))
                })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                app.is_profile_loading = false;
                if let Some((persona_name, avatar_path)) = fetched {
                    if app.state.steam_id == steam_id {
                        if persona_name.is_some() {
                            app.state.steam_persona_name = persona_name;
                        }
                        if avatar_path.is_some() {
                            app.state.steam_avatar_path = avatar_path;
                        }
                        app.persist_state();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn on_steam_openid_login_click(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cancel_steam_openid_login();
        self.error_message = None;

        let session = match api::SteamOpenIdSession::start() {
            Ok(s) => s,
            Err(err) => {
                self.error_message = Some(err.to_string());
                cx.notify();
                return;
            }
        };

        let auth_url = session.auth_url.clone();
        let lang = self.lang();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.steam_login_cancel = Some(cancel_flag.clone());
        self.is_steam_login_waiting = true;
        cx.open_url(&auth_url);
        cx.notify();

        let cancel_for_check = cancel_flag.clone();
        self.steam_login_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { session.wait_for_callback(lang, cancel_flag) })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                let was_cancelled = cancel_for_check.load(Ordering::Relaxed);
                app.is_steam_login_waiting = false;
                app.steam_login_cancel = None;
                app.steam_login_task = None;

                match result {
                    Ok(steam_id) => {
                        app.steam_input.set_value(steam_id);
                        app.start_steam_account_sync(cx);
                    }
                    Err(err) => {
                        if !was_cancelled {
                            app.error_message = Some(err.to_string());
                        }
                        cx.notify();
                    }
                }
            });
        }));
    }

    fn on_close_steam_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cancel_steam_openid_login();
        if self.is_linking_steam {
            self.sync_task = None;
            self.is_linking_steam = false;
            self.is_syncing = false;
            self.status_message = None;
        }
        self.confirm_unlink_steam = false;
        self.show_steam_modal = false;
        cx.notify();
    }

    fn on_unlink_steam_account(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cancel_steam_openid_login();
        self.confirm_unlink_steam = false;
        self.state.steam_id.clear();
        self.state.steam_persona_name = None;
        self.state.steam_avatar_path = None;
        self.steam_input.clear();
        self.show_steam_modal = false;
        self.persist_state();
        self.status_message = Some(match self.lang() {
            AppLanguage::PtBr => "Conta Steam desvinculada.".to_string(),
            AppLanguage::EsEs => "Cuenta Steam desvinculada.".to_string(),
            AppLanguage::JaJp => "Steamアカウントの連携を解除しました。".to_string(),
            _ => "Steam account unlinked.".to_string(),
        });
        cx.notify();
    }

    fn on_steam_input_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.keystroke.key.as_str() {
            "enter" => {
                self.start_steam_account_sync(cx);
                return;
            }
            "escape" => {
                if self.steam_input.has_selection() {
                    self.steam_input.clear_selection();
                } else {
                    self.cancel_steam_openid_login();
                    self.show_steam_modal = false;
                }
                cx.notify();
                return;
            }
            _ => {}
        }

        let (changed, handled) = self.steam_input.handle_key(event, cx);
        if changed {
            self.error_message = None;
            cx.notify();
        } else if handled {
            cx.notify();
        }
    }

    fn on_steam_paste_click(
        &mut self,
        _event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.steam_input.focus);
        if self.steam_input.paste_from_clipboard(cx) {
            self.error_message = None;
            cx.notify();
        }
    }

    /// Merges a fresh Steam wishlist snapshot into `app.state.games`:
    /// - Adds new Steam wishlist games (`GameSource::SteamWishlist`)
    /// - Removes `GameSource::SteamWishlist` games that are no longer on Steam
    /// - If a manually added (`GameSource::Manual`) game now appears in the player's Steam wishlist,
    ///   it is automatically promoted to `GameSource::SteamWishlist` (leaving "Fora da wishlist")
    /// - Any remaining `GameSource::Manual` games stay preserved independently!
    fn merge_synced_steam_wishlist(
        app: &mut WishlistApp,
        steam_id: String,
        raw_items: Vec<api::RawWishlistItem>,
    ) {
        let mut manual_by_id: HashMap<u64, WishlistGame> = HashMap::new();
        let mut manual_order: Vec<u64> = Vec::new();
        let mut old_steam_by_id: HashMap<u64, WishlistGame> = HashMap::new();

        // Always preserve previously loaded games by AppID (names, covers, historical lows)
        // even after unlinking and re-linking, so re-syncing is instantaneous!
        for game in app.state.games.drain(..) {
            if game.source == GameSource::Manual {
                manual_order.push(game.appid);
                manual_by_id.insert(game.appid, game);
            } else {
                old_steam_by_id.insert(game.appid, game);
            }
        }

        app.state.steam_id = steam_id;

        // Build updated Steam wishlist games; promote any Manual game that is now on Steam!
        let mut synced_steam = Vec::with_capacity(raw_items.len());
        for item in raw_items {
            if let Some(mut promoted) = manual_by_id.remove(&item.appid) {
                promoted.priority = item.priority;
                promoted.date_added = item.date_added;
                promoted.source = GameSource::SteamWishlist;
                synced_steam.push(promoted);
            } else if let Some(mut old) = old_steam_by_id.remove(&item.appid) {
                old.priority = item.priority;
                old.date_added = item.date_added;
                old.source = GameSource::SteamWishlist;
                synced_steam.push(old);
            } else {
                synced_steam.push(WishlistGame::new_pending(
                    item.appid,
                    item.priority,
                    item.date_added,
                    GameSource::SteamWishlist,
                ));
            }
        }

        // Remaining games not on Steam stay in their original manual order
        let mut combined = Vec::with_capacity(manual_by_id.len() + synced_steam.len());
        for appid in manual_order {
            if let Some(manual_game) = manual_by_id.remove(&appid) {
                combined.push(manual_game);
            }
        }
        combined.extend(synced_steam);
        app.state.games = combined;
    }

    fn start_steam_account_sync(&mut self, cx: &mut Context<Self>) {
        let steam_id = match api::normalize_steam_id(&self.steam_input.value) {
            Ok(id) => id,
            Err(err) => {
                self.error_message = Some(err.to_string());
                cx.notify();
                return;
            }
        };

        let lang = self.lang();
        let currency = self.currency();
        if self.state.steam_id != steam_id {
            self.state.steam_persona_name = None;
            self.state.steam_avatar_path = None;
        }
        self.cancel_steam_openid_login();
        self.show_steam_modal = true;
        self.is_linking_steam = true;
        self.is_syncing = true;
        self.error_message = None;
        self.rate_limit_notice = None;
        self.progress_done = 0;
        self.progress_total = 0;
        self.status_message = Some(match lang {
            AppLanguage::PtBr => "Sincronizando conta Steam...".to_string(),
            AppLanguage::EsEs => "Sincronizando cuenta Steam...".to_string(),
            AppLanguage::JaJp => "Steamアカウントを同期中...".to_string(),
            _ => "Syncing Steam account...".to_string(),
        });
        cx.notify();

        let storage = self.storage.clone();

        self.sync_task = Some(cx.spawn(async move |this, cx| {
            let sid_clone = steam_id.clone();
            let storage_profile = storage.clone();
            let wishlist_res = cx
                .background_executor()
                .spawn(async move {
                    let wishlist = api::fetch_wishlist(&sid_clone);
                    let rate = api::fetch_usd_exchange_rate(currency);
                    let profile = api::fetch_steam_profile(&sid_clone).map(|p| {
                        let avatar_path = p.avatar_url.as_deref().and_then(|url| {
                            let bytes = api::download_cover_image(url).ok()?;
                            storage_profile.save_avatar(&sid_clone, &bytes).ok()
                        });
                        (p.persona_name, avatar_path)
                    });
                    (wishlist, rate, profile)
                })
                .await;

            let (raw_items, usd_rate, profile_res) = match wishlist_res {
                (Ok(items), rate, prof) => (items, rate, prof),
                (Err(err), _, _) => {
                    let _ = this.update(&mut *cx, |app, cx| {
                        app.is_linking_steam = false;
                        app.is_syncing = false;
                        app.status_message = None;
                        app.error_message = Some(err.to_string());
                        cx.notify();
                    });
                    return;
                }
            };

            let targets: Vec<u64> = match this.update(&mut *cx, |app, cx| {
                app.is_linking_steam = false;
                app.show_steam_modal = false;
                if let Some(rate) = usd_rate {
                    app.state.usd_to_brl = Some(rate);
                }
                if let Some((persona_name, avatar_path)) = profile_res {
                    app.state.steam_persona_name = persona_name;
                    app.state.steam_avatar_path = avatar_path;
                }
                Self::merge_synced_steam_wishlist(app, steam_id.clone(), raw_items);
                app.state.last_updated_at = Some(Utc::now());
                app.persist_state();

                let to_fetch: Vec<u64> = app
                    .state
                    .games
                    .iter()
                    .filter(|g| !matches!(g.status, LoadStatus::Loaded) || g.cover_path.is_none())
                    .map(|g| g.appid)
                    .collect();

                app.progress_done = 0;
                app.progress_total = to_fetch.len();
                cx.notify();

                to_fetch
            }) {
                Ok(list) => list,
                Err(_) => return,
            };

            if targets.is_empty() {
                let _ = this.update(&mut *cx, |app, cx| {
                    app.is_syncing = false;
                    app.status_message = Some(match app.lang() {
                        AppLanguage::PtBr => "Conta Steam sincronizada.".to_string(),
                        AppLanguage::EsEs => "Cuenta Steam sincronizada.".to_string(),
                        AppLanguage::JaJp => "Steamアカウントを同期しました。".to_string(),
                        _ => "Steam account synced.".to_string(),
                    });
                    app.persist_state();
                    cx.notify();
                });
                return;
            }

            Self::run_progressive_enrichment(this, cx, storage, targets, lang, currency).await;
        }));
    }

    // --- Fast Refresh (Syncs linked Steam account if present + updates prices + triggers notifications) ---

    fn on_refresh_click(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.refresh_prices_fast(false, cx);
    }

    fn refresh_prices_fast(&mut self, is_auto: bool, cx: &mut Context<Self>) {
        let lang = self.lang();
        let currency = self.currency();
        let linked_steam_id = self.state.steam_id.trim().to_string();

        if self.state.games.is_empty() && linked_steam_id.is_empty() {
            if !is_auto {
                self.error_message = Some(match lang {
                    AppLanguage::PtBr => {
                        "Adicione jogos pela busca ou sincronize uma conta Steam primeiro."
                            .to_string()
                    }
                    AppLanguage::EsEs => {
                        "Añade juegos desde la búsqueda o sincroniza tu cuenta Steam.".to_string()
                    }
                    AppLanguage::JaJp => {
                        "検索からゲームを追加するかSteamアカウントを同期してください。"
                            .to_string()
                    }
                    _ => "Add games via search or sync a Steam account first.".to_string(),
                });
                cx.notify();
            }
            return;
        }

        self.is_syncing = true;
        self.error_message = None;
        self.rate_limit_notice = None;
        self.progress_done = 0;
        self.progress_total = self.state.games.len();
        self.status_message = Some(match (lang, is_auto) {
            (AppLanguage::PtBr, true) => "Auto-atualização: sincronizando...".to_string(),
            (AppLanguage::PtBr, false) => {
                format!("Atualizando preços ({})...", currency.code())
            }
            (AppLanguage::EsEs, true) => "Auto-actualización: sincronizando...".to_string(),
            (AppLanguage::EsEs, false) => {
                format!("Actualizando precios ({})...", currency.code())
            }
            (AppLanguage::JaJp, _) => format!("更新中 ({})...", currency.code()),
            (_, true) => "Auto-refresh: syncing...".to_string(),
            (_, false) => format!("Updating prices ({})...", currency.code()),
        });
        cx.notify();

        let storage = self.storage.clone();

        self.sync_task = Some(cx.spawn(async move |this, cx| {
            // Stage 0: If a Steam account is linked, sync additions/removals (preserving manual games!)
            let (synced_wishlist, usd_rate) = cx
                .background_executor()
                .spawn(async move {
                    let wl = if !linked_steam_id.is_empty() {
                        api::fetch_wishlist(&linked_steam_id).ok()
                    } else {
                        None
                    };
                    let rate = api::fetch_usd_exchange_rate(currency);
                    (wl, rate)
                })
                .await;

            let (loaded_ids, pending_ids) = match this.update(&mut *cx, |app, cx| {
                if let Some(rate) = usd_rate {
                    app.state.usd_to_brl = Some(rate);
                }
                if let Some(raw_items) = synced_wishlist {
                    let sid = app.state.steam_id.clone();
                    Self::merge_synced_steam_wishlist(app, sid, raw_items);
                }

                let loaded: Vec<u64> = app
                    .state
                    .games
                    .iter()
                    .filter(|g| matches!(g.status, LoadStatus::Loaded) && g.name.is_some())
                    .map(|g| g.appid)
                    .collect();
                let pending: Vec<u64> = app
                    .state
                    .games
                    .iter()
                    .filter(|g| !matches!(g.status, LoadStatus::Loaded) || g.cover_path.is_none())
                    .map(|g| g.appid)
                    .collect();

                app.progress_done = 0;
                app.progress_total = loaded.len() + pending.len();
                app.persist_state();
                cx.notify();
                (loaded, pending)
            }) {
                Ok(v) => v,
                Err(_) => return,
            };

            // Stage 1: Fast batch price updates (25 per request) + detect price drops for notifications!
            let mut notified_games: Vec<(String, String, u32, bool)> = Vec::new();
            let mut done = 0usize;

            for chunk in loaded_ids.chunks(25) {
                let ids = chunk.to_vec();
                let batch_len = ids.len();
                let batch_res = cx
                    .background_executor()
                    .spawn(async move { api::fetch_batch_prices(&ids, currency) })
                    .await;

                done += batch_len;
                let updated = this.update(&mut *cx, |app, cx| {
                    let notif_mode = app.state.notification_mode;
                    let rate = app.state.usd_to_brl;
                    if let Ok(price_map) = batch_res {
                        for (appid, fresh_price) in price_map {
                            if let Some(game) =
                                app.state.games.iter_mut().find(|g| g.appid == appid)
                            {
                                let was_on_sale = game.price.is_on_sale();
                                let prev_cents = game.price.current_cents;
                                let was_best = game.price.is_at_historical_low(rate);

                                game.price.currency = fresh_price.currency;
                                if fresh_price.base_cents.is_some() {
                                    game.price.base_cents = fresh_price.base_cents;
                                    game.price.base_formatted = fresh_price.base_formatted;
                                }
                                game.price.current_cents = fresh_price.current_cents;
                                game.price.current_formatted = fresh_price.current_formatted;
                                game.price.discount_percent = fresh_price.discount_percent;
                                game.price.lowest_observed_cents = match (
                                    game.price.lowest_observed_cents,
                                    fresh_price.current_cents,
                                ) {
                                    (Some(a), Some(b)) => Some(a.min(b)),
                                    (Some(a), None) => Some(a),
                                    (None, Some(b)) => Some(b),
                                    (None, None) => None,
                                };
                                if let Some(cur) = fresh_price.current_cents {
                                    game.price
                                        .record_price_point(cur, fresh_price.discount_percent);
                                }
                                game.last_fetched_at = Some(Utc::now());

                                let now_on_sale = game.price.is_on_sale();
                                let now_best = game.price.is_at_historical_low(rate);
                                let price_dropped = match (prev_cents, game.price.current_cents) {
                                    (Some(old), Some(new)) => new < old,
                                    _ => false,
                                };

                                let triggered_sale =
                                    (!was_on_sale && now_on_sale) || (now_on_sale && price_dropped);
                                let should_notify = match notif_mode {
                                    NotificationMode::Off => false,
                                    NotificationMode::AllSales => triggered_sale,
                                    NotificationMode::FavoritesOnly => {
                                        game.is_favorite && triggered_sale
                                    }
                                    NotificationMode::BestPrice => {
                                        (!was_best && now_best) || (now_best && price_dropped)
                                    }
                                    NotificationMode::Discount50 => {
                                        game.price.discount_percent >= 50 && triggered_sale
                                    }
                                    NotificationMode::Discount75 => {
                                        game.price.discount_percent >= 75 && triggered_sale
                                    }
                                };

                                if should_notify {
                                    notified_games.push((
                                        game.display_name(),
                                        game.price.display_current_price(lang, currency),
                                        game.price.discount_percent,
                                        now_best,
                                    ));
                                }
                            }
                        }
                    }
                    app.progress_done = done;
                    app.state.last_updated_at = Some(Utc::now());
                    app.persist_state();
                    cx.notify();
                });
                if updated.is_err() {
                    return;
                }

                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
            }

            // Fire native OS notification if any tracked games dropped into sale / best price!
            if !notified_games.is_empty() {
                if notified_games.len() == 1 {
                    let (name, price, disc, is_best) = &notified_games[0];
                    let title = if *is_best {
                        "Waitlist — ★ Melhor Preço!"
                    } else {
                        "Waitlist — Promoção!"
                    };
                    let body = format!("{} por {} (-{}%)", name, price, disc);
                    system::send_notification(title, &body);
                } else {
                    let first_name = &notified_games[0].0;
                    let body = format!(
                        "{} e mais {} jogos entraram em promoção!",
                        first_name,
                        notified_games.len() - 1
                    );
                    system::send_notification("Waitlist — Novas promoções!", &body);
                }
            }

            // Stage 2: Enrich any newly added / pending games (Steam Phase 1 + CheapShark Phase 2)
            let rate_limited = if !pending_ids.is_empty() {
                Self::run_progressive_enrichment(
                    this.clone(),
                    cx,
                    storage,
                    pending_ids,
                    lang,
                    currency,
                )
                .await
            } else {
                Self::run_cheapshark_records_phase(this.clone(), cx).await
            };

            let _ = this.update(&mut *cx, |app, cx| {
                app.is_syncing = false;
                app.state.last_updated_at = Some(Utc::now());
                app.rate_limit_notice = if rate_limited {
                    Some(Self::cheapshark_rate_limit_notice(app.lang()))
                } else {
                    None
                };
                app.status_message = Some(match app.lang() {
                    AppLanguage::PtBr => format!(
                        "Atualizado ({} em promoção).",
                        app.state.on_sale_count()
                    ),
                    AppLanguage::EsEs => format!(
                        "Actualizado ({} en oferta).",
                        app.state.on_sale_count()
                    ),
                    AppLanguage::JaJp => {
                        format!("更新完了（セール中 {}件）", app.state.on_sale_count())
                    }
                    _ => format!("Updated ({} on sale).", app.state.on_sale_count()),
                });
                app.persist_state();
                cx.notify();
            });
        }));
    }

    fn on_stop_click(&mut self, _event: &ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.sync_task = None;
        self.is_syncing = false;
        for game in &mut self.state.games {
            if matches!(game.status, LoadStatus::Loading) {
                game.status = LoadStatus::Pending;
            }
        }
        self.status_message = Some(match self.lang() {
            AppLanguage::PtBr => "Atualização pausada.".to_string(),
            AppLanguage::EsEs => "Actualización pausada.".to_string(),
            AppLanguage::JaJp => "更新を一時停止しました。".to_string(),
            _ => "Sync paused.".to_string(),
        });
        self.persist_state();
        cx.notify();
    }

    // --- Clear / Import / Export ---

    fn on_open_clear_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.show_clear_modal = true;
        cx.notify();
    }

    fn on_cancel_clear_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_clear_modal = false;
        cx.notify();
    }

    fn on_confirm_clear_waitlist(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keep_interval = self.state.auto_refresh_minutes;
        let keep_lang = self.state.language;
        let keep_currency = self.state.currency;
        let keep_notif = self.state.notification_mode;
        let keep_open_in = self.state.open_links_in;
        let keep_login = self.state.launch_at_login;
        let keep_hide_dock = self.state.hide_dock_icon_on_close;
        let keep_welcome = self.state.has_seen_welcome;
        let keep_auto_upd = self.state.auto_check_updates;
        let keep_dismissed_upd = self.state.dismissed_update_version.clone();

        self.sync_task = None;
        self.is_syncing = false;
        self.show_clear_modal = false;
        self.open_menu = OpenMenu::None;
        self.state = AppState {
            auto_refresh_minutes: keep_interval,
            language: keep_lang,
            currency: keep_currency,
            notification_mode: keep_notif,
            open_links_in: keep_open_in,
            launch_at_login: keep_login,
            hide_dock_icon_on_close: keep_hide_dock,
            has_seen_welcome: keep_welcome,
            auto_check_updates: keep_auto_upd,
            dismissed_update_version: keep_dismissed_upd,
            ..Default::default()
        };
        self.steam_input.clear();
        self.planned_appids.clear();
        self.checked_cart_appids.clear();
        self.active_page = ActivePage::Waitlist;
        self.detail_modal_appid = None;
        self.budget_input.clear();
        self.filter = FilterMode::All;
        self.sort = SortMode::WishlistOrder;
        self.progress_done = 0;
        self.progress_total = 0;
        self.rate_limit_notice = None;
        self.error_message = None;
        self.status_message = Some(match keep_lang {
            AppLanguage::PtBr => "Waitlist limpa.".to_string(),
            AppLanguage::EsEs => "Waitlist vaciada.".to_string(),
            AppLanguage::JaJp => "リストをクリアしました。".to_string(),
            _ => "Waitlist cleared.".to_string(),
        });
        self.persist_state();
        cx.notify();
    }

    fn on_export_click(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        if self.state.games.is_empty() {
            return;
        }

        let dir = default_dialog_dir();
        let suggested = if self.state.steam_id.is_empty() {
            "waitlist-backup.json".to_string()
        } else {
            format!("waitlist-{}.json", self.state.steam_id)
        };

        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        let storage = self.storage.clone();
        let snapshot = self.state.clone();

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };

            let result = cx
                .background_executor()
                .spawn(async move { storage.export_to_path(&snapshot, &path).map(|_| path) })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                match result {
                    Ok(saved_path) => {
                        app.error_message = None;
                        let name = saved_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("waitlist.json");
                        app.status_message = Some(format!("Export → {}", name));
                    }
                    Err(err) => {
                        app.error_message = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn on_import_click(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Waitlist JSON".into()),
        });
        let storage = self.storage.clone();

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };

            let result = cx
                .background_executor()
                .spawn(async move { storage.import_from_path(&path) })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                match result {
                    Ok(mut imported_state) => {
                        let count = imported_state.games.len();
                        imported_state.launch_at_login = app.state.launch_at_login;

                        app.sync_task = None;
                        app.is_syncing = false;
                        app.error_message = None;
                        app.steam_input.set_value(imported_state.steam_id.clone());
                        app.state = imported_state;
                        app.persist_state();
                        app.restart_auto_refresh_timer(cx);

                        let needs_fetch = app.state.games.iter().any(|g| {
                            !matches!(g.status, LoadStatus::Loaded) || g.cover_path.is_none()
                        });

                        app.status_message = Some(format!("Import: {} jogos", count));
                        if !app.state.steam_id.is_empty()
                            && (app.state.steam_persona_name.is_none()
                                || app.state.steam_avatar_path.is_none())
                        {
                            app.fetch_steam_profile_async(cx);
                        }
                        if needs_fetch {
                            app.resume_pending_games(cx);
                        }
                    }
                    Err(err) => {
                        app.error_message = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn resume_pending_games(&mut self, cx: &mut Context<Self>) {
        let targets: Vec<u64> = self
            .state
            .games
            .iter()
            .filter(|g| {
                matches!(g.status, LoadStatus::Pending | LoadStatus::Failed(_))
                    || g.cover_path.is_none()
            })
            .map(|g| g.appid)
            .collect();

        if targets.is_empty() {
            return;
        }

        let lang = self.lang();
        let currency = self.currency();
        self.is_syncing = true;
        self.error_message = None;
        self.rate_limit_notice = None;
        self.progress_done = 0;
        self.progress_total = targets.len();

        let storage = self.storage.clone();
        self.sync_task = Some(cx.spawn(async move |this, cx| {
            Self::run_progressive_enrichment(this, cx, storage, targets, lang, currency).await;
        }));
    }

    fn apply_game_fetch_result(app: &mut WishlistApp, result: GameFetchResult) {
        if let Some(game) = app.state.games.iter_mut().find(|g| g.appid == result.appid) {
            match result.details {
                Ok(det) => {
                    let prev_lowest_observed = game.price.lowest_observed_cents;
                    let prev_hist_usd = game.price.historical_low_usd;
                    let prev_hist_max_disc = game.price.historical_max_discount;
                    let prev_hist_date = game.price.historical_low_date;
                    let prev_hist_checked = game.price.historical_checked_at;
                    let prev_ext_store = game.price.best_external_store.clone();
                    let prev_ext_price = game.price.best_external_price_usd;
                    let prev_ext_deal = game.price.best_external_deal_id.clone();
                    let prev_history = game.price.price_history.clone();

                    if game.name.is_none() {
                        game.name = Some(det.name);
                    }
                    if game.header_image_url.is_none() {
                        game.header_image_url = det.header_image;
                    }
                    if let Some(path) = result.cover_path {
                        game.cover_path = Some(path);
                    }

                    let mut new_price = det.price;
                    new_price.price_history = prev_history;
                    if let Some(cur) = new_price.current_cents {
                        new_price.record_price_point(cur, new_price.discount_percent);
                    }
                    new_price.lowest_observed_cents =
                        match (prev_lowest_observed, new_price.current_cents) {
                            (Some(a), Some(b)) => Some(a.min(b)),
                            (Some(a), None) => Some(a),
                            (None, Some(b)) => Some(b),
                            (None, None) => None,
                        };

                    match result.historical_low {
                        Some(api::CheapSharkLookup::Found(hist)) => {
                            new_price.historical_low_usd = hist.price_usd.or(prev_hist_usd);
                            new_price.historical_max_discount =
                                hist.max_discount_percent.or(prev_hist_max_disc);
                            new_price.historical_low_date = hist.date.or(prev_hist_date);
                            new_price.best_external_store = hist.best_external_store;
                            new_price.best_external_price_usd = hist.best_external_price_usd;
                            new_price.best_external_deal_id = hist.best_external_deal_id;
                            new_price.historical_checked_at = Some(Utc::now());
                        }
                        Some(api::CheapSharkLookup::NotFound) => {
                            new_price.historical_low_usd = prev_hist_usd;
                            new_price.historical_max_discount = prev_hist_max_disc;
                            new_price.historical_low_date = prev_hist_date;
                            new_price.best_external_store = prev_ext_store;
                            new_price.best_external_price_usd = prev_ext_price;
                            new_price.best_external_deal_id = prev_ext_deal;
                            new_price.historical_checked_at = Some(Utc::now());
                        }
                        Some(api::CheapSharkLookup::RateLimited)
                        | Some(api::CheapSharkLookup::Error)
                        | None => {
                            new_price.historical_low_usd = prev_hist_usd;
                            new_price.historical_max_discount = prev_hist_max_disc;
                            new_price.historical_low_date = prev_hist_date;
                            new_price.best_external_store = prev_ext_store;
                            new_price.best_external_price_usd = prev_ext_price;
                            new_price.best_external_deal_id = prev_ext_deal;
                            new_price.historical_checked_at = prev_hist_checked;
                        }
                    }

                    game.price = new_price;
                    game.status = LoadStatus::Loaded;
                    game.last_fetched_at = Some(Utc::now());
                }
                Err(err) => {
                    if game.name.is_none() {
                        game.status = LoadStatus::Failed(err);
                    }
                }
            }
        }
    }

    fn cheapshark_rate_limit_notice(lang: AppLanguage) -> String {
        match lang {
            AppLanguage::PtBr => "Limite temporário da API de histórico (CheapShark) — alguns recordes serão carregados na próxima atualização.".to_string(),
            AppLanguage::EsEs => "Límite temporal de CheapShark — algunos récords se cargarán en la próxima actualización.".to_string(),
            AppLanguage::JaJp => "CheapSharkのレート制限中 — 一部の最安値は次回更新時に自動取得されます。".to_string(),
            _ => "CheapShark historical price limit reached — remaining all-time lows will load on the next refresh.".to_string(),
        }
    }

    /// Phase 1 (Steam ONLY — fast, never blocked by CheapShark):
    /// Fetches Steam game details + cover images, then runs Phase 2 (batched CheapShark records).
    /// Returns `true` if CheapShark hit a temporary rate limit during Phase 2.
    async fn run_progressive_enrichment(
        this: gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
        storage: Storage,
        targets: Vec<u64>,
        lang: AppLanguage,
        currency: StoreCurrency,
    ) -> bool {
        let total = targets.len();

        for (index, appid) in targets.into_iter().enumerate() {
            let existing_cover = match this.update(&mut *cx, |app, cx| {
                let mut cover = None;
                if let Some(game) = app.state.games.iter_mut().find(|g| g.appid == appid) {
                    if !matches!(game.status, LoadStatus::Loaded) {
                        game.status = LoadStatus::Loading;
                    }
                    cover = game.cover_path.clone().filter(|p| p.exists());
                }
                app.status_message = Some(match app.lang() {
                    AppLanguage::PtBr => {
                        format!("Etapa 1/2: Carregando jogos e preços ({}/{})...", index + 1, total)
                    }
                    AppLanguage::EsEs => {
                        format!("Paso 1/2: Cargando juegos y precios ({}/{})...", index + 1, total)
                    }
                    AppLanguage::JaJp => {
                        format!("ステップ 1/2: ゲーム情報を取得中 ({}/{})...", index + 1, total)
                    }
                    _ => format!("Step 1/2: Loading games & prices ({}/{})...", index + 1, total),
                });
                cx.notify();
                cover
            }) {
                Ok(v) => v,
                Err(_) => return false,
            };

            let storage_clone = storage.clone();
            let result: GameFetchResult = cx
                .background_executor()
                .spawn(async move {
                    let details = api::fetch_steam_app_details(appid, lang, currency)
                        .map_err(|e| e.to_string());

                    let mut cover_path = existing_cover;
                    if let Ok(ref det) = details {
                        if cover_path.is_none() {
                            if let Some(ref url) = det.header_image {
                                if let Ok(bytes) = api::download_cover_image(url) {
                                    if let Ok(saved) = storage_clone.save_cover(appid, &bytes) {
                                        cover_path = Some(saved);
                                    }
                                }
                            }
                        }
                    }

                    GameFetchResult {
                        appid,
                        details,
                        cover_path,
                        historical_low: None,
                    }
                })
                .await;

            let updated = this.update(&mut *cx, |app, cx| {
                Self::apply_game_fetch_result(app, result);
                app.progress_done = index + 1;
                app.state.last_updated_at = Some(Utc::now());
                app.persist_state();
                cx.notify();
            });

            if updated.is_err() {
                return false;
            }

            if index + 1 < total {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
            }
        }

        // Phase 2: Fetch missing RECORDE values in batches with Circuit Breaker
        let rate_limited = Self::run_cheapshark_records_phase(this.clone(), cx).await;

        let _ = this.update(&mut *cx, |app, cx| {
            app.is_syncing = false;
            app.state.last_updated_at = Some(Utc::now());
            app.rate_limit_notice = if rate_limited {
                Some(Self::cheapshark_rate_limit_notice(app.lang()))
            } else {
                None
            };
            app.status_message = None;
            app.persist_state();
            cx.notify();
        });

        rate_limited
    }

    /// Phase 2 (Batched CheapShark with Circuit Breaker):
    /// Resolves CheapShark IDs and fetches up to 20 games' historical lows per single batch call.
    /// Trips the circuit breaker immediately after 2 consecutive HTTP 429s so the app never stalls.
    async fn run_cheapshark_records_phase(
        this: gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
    ) -> bool {
        let now = Utc::now();
        let missing_hist: Vec<(u64, Option<String>)> = match this.update(&mut *cx, |app, _cx| {
            app.state
                .games
                .iter()
                .filter(|g| {
                    let cooldown_elapsed = g
                        .price
                        .historical_checked_at
                        .map(|ts| now - ts >= chrono::Duration::hours(24))
                        .unwrap_or(true);
                    matches!(g.status, LoadStatus::Loaded)
                        && !g.price.is_free
                        && g.price.base_cents.is_some()
                        && g.price.historical_low_usd.is_none()
                        && g.price.historical_max_discount.is_none()
                        && cooldown_elapsed
                })
                .map(|g| (g.appid, g.name.clone()))
                .collect()
        }) {
            Ok(v) => v,
            Err(_) => return false,
        };

        if missing_hist.is_empty() {
            return false;
        }

        let total_missing = missing_hist.len();
        let mut processed = 0usize;
        let mut consecutive_429 = 0u32;

        for chunk in missing_hist.chunks(20) {
            let mut resolved_pairs: Vec<(u64, String)> = Vec::new();
            let mut not_found_ids: Vec<u64> = Vec::new();

            for (appid, title) in chunk {
                let appid = *appid;
                let title_clone = title.clone();
                let current_idx = processed + 1;

                let _ = this.update(&mut *cx, |app, cx| {
                    app.is_syncing = true;
                    app.progress_done = processed;
                    app.progress_total = total_missing;
                    app.status_message = Some(match app.lang() {
                        AppLanguage::PtBr => format!(
                            "Etapa 2/2: Carregando histórico de preços ({}/{})...",
                            current_idx, total_missing
                        ),
                        AppLanguage::EsEs => format!(
                            "Paso 2/2: Cargando historial de precios ({}/{})...",
                            current_idx, total_missing
                        ),
                        AppLanguage::JaJp => format!(
                            "ステップ 2/2: 価格履歴を取得中 ({}/{})...",
                            current_idx, total_missing
                        ),
                        _ => format!(
                            "Step 2/2: Loading price history ({}/{})...",
                            current_idx, total_missing
                        ),
                    });
                    cx.notify();
                });

                let lookup_res = cx
                    .background_executor()
                    .spawn(async move {
                        api::lookup_cheapshark_game_id(appid, title_clone.as_deref())
                    })
                    .await;

                match lookup_res {
                    Ok(Some(gid)) => {
                        consecutive_429 = 0;
                        resolved_pairs.push((appid, gid));
                    }
                    Ok(None) => {
                        consecutive_429 = 0;
                        not_found_ids.push(appid);
                    }
                    Err(api::CheapSharkErr::RateLimited) => {
                        consecutive_429 += 1;
                        if consecutive_429 >= 2 {
                            // Flush any pairs already resolved in this chunk before tripping breaker
                            break;
                        }
                    }
                    Err(api::CheapSharkErr::Other) => {}
                }

                processed += 1;
                cx.background_executor()
                    .timer(Duration::from_millis(350))
                    .await;
            }

            // Apply 24h cooldown for games cleanly reported as not found on CheapShark
            if !not_found_ids.is_empty() {
                let _ = this.update(&mut *cx, |app, _cx| {
                    let ts = Utc::now();
                    for appid in &not_found_ids {
                        if let Some(g) = app.state.games.iter_mut().find(|g| g.appid == *appid) {
                            g.price.historical_checked_at = Some(ts);
                        }
                    }
                    app.persist_state();
                });
            }

            // Single batch request for up to 20 games' historical low details!
            if !resolved_pairs.is_empty() {
                let gids: Vec<String> = resolved_pairs.iter().map(|(_, g)| g.clone()).collect();
                let batch_res = cx
                    .background_executor()
                    .spawn(async move { api::fetch_cheapshark_batch_details(&gids) })
                    .await;

                match batch_res {
                    Ok(details_map) => {
                        let ok = this.update(&mut *cx, |app, cx| {
                            let ts = Utc::now();
                            for (appid, gid) in &resolved_pairs {
                                if let Some(game) =
                                    app.state.games.iter_mut().find(|g| g.appid == *appid)
                                {
                                    game.price.historical_checked_at = Some(ts);
                                    if let Some(h) = details_map.get(gid) {
                                        game.price.historical_low_usd =
                                            h.price_usd.or(game.price.historical_low_usd);
                                        game.price.historical_max_discount = h
                                            .max_discount_percent
                                            .or(game.price.historical_max_discount);
                                        game.price.historical_low_date =
                                            h.date.or(game.price.historical_low_date);
                                        game.price.best_external_store =
                                            h.best_external_store.clone();
                                        game.price.best_external_price_usd =
                                            h.best_external_price_usd;
                                        game.price.best_external_deal_id =
                                            h.best_external_deal_id.clone();
                                    }
                                }
                            }
                            app.progress_done = processed;
                            app.persist_state();
                            cx.notify();
                        });
                        if ok.is_err() {
                            return false;
                        }
                    }
                    Err(api::CheapSharkErr::RateLimited) => {
                        return true;
                    }
                    Err(api::CheapSharkErr::Other) => {}
                }
            }

            if consecutive_429 >= 2 {
                return true;
            }
        }

        false
    }

    /// Compact max-budget filter input in the toolbar ("Até R$ 100,00")
    fn render_budget_box(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let currency = self.currency();
        let is_focused = self.budget_input.focus.is_focused(window);
        let is_empty = self.budget_input.value.is_empty();
        let is_active = parse_price_to_cents(&self.budget_input.value, currency).is_some();

        let prefix = match lang {
            AppLanguage::PtBr => "Até",
            AppLanguage::EsEs => "Hasta",
            AppLanguage::JaJp => "上限",
            _ => "Max",
        };
        let placeholder = currency.placeholder_example();

        div()
            .id("waitlist-budget-input")
            .w(px(148.0))
            .flex_shrink_0()
            .h(px(34.0))
            .px(px(9.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            
            .bg(rgb(STEAM_INPUT_BG))
            .border_1()
            .border_color(if is_focused || is_active {
                rgb(STEAM_SALE_LIME)
            } else {
                rgb(STEAM_BORDER)
            })
            .hover(|s| {
                s.border_color(if is_focused || is_active {
                    rgb(STEAM_SALE_LIME)
                } else {
                    rgb(0x4b7496)
                })
            })
            .cursor_text()
            .track_focus(&self.budget_input.focus)
            .on_key_down(cx.listener(Self::on_budget_input_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev, window, cx| {
                    cx.stop_propagation();
                    this.open_menu = OpenMenu::None;
                    window.focus(&this.budget_input.focus);
                    this.budget_input.handle_mouse_down(ev);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev, _w, cx| {
                if this.budget_input.handle_mouse_move(ev) {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, _cx| {
                    this.budget_input.handle_mouse_up();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, _cx| {
                    this.budget_input.handle_mouse_up();
                }),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if is_active {
                        rgb(STEAM_SALE_LIME)
                    } else {
                        rgb(STEAM_TEXT_MUTED)
                    })
                    .child(prefix),
            )
            .child(self.budget_input.render_canvas(placeholder, is_focused))
            .when(!is_empty, |el| {
                el.child(
                    div()
                        .id("btn-clear-budget")
                        .w(px(18.0))
                        .h(px(18.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        
                        .hover(|s| s.bg(rgb(STEAM_BTN_SEC_HOVER)).text_color(rgb(STEAM_TEXT)))
                        .cursor_pointer()
                        .text_xs()
                        .text_color(rgb(STEAM_TEXT_MUTED))
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            cx.stop_propagation();
                            this.budget_input.clear();
                            cx.notify();
                        }))
                        .child("×"),
                )
            })
    }

    /// Dedicated Steam-style Cart / Sale Planner page (compact 1-game-per-row table).
    fn render_cart_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let currency = self.currency();
        let usd_rate = self.state.usd_to_brl;
        let max_budget = parse_price_to_cents(&self.budget_input.value, currency);

        let planned_games: Vec<&WishlistGame> = self
            .state
            .games
            .iter()
            .filter(|g| self.planned_appids.contains(&g.appid))
            .collect();

        let count = planned_games.len();
        let mut base_total_cents = 0u64;
        let mut total_cents = 0u64;
        let mut savings_cents = 0u64;

        for game in &planned_games {
            if !game.price.is_free {
                if let Some(cur) = game.price.current_cents {
                    total_cents = total_cents.saturating_add(cur);
                    let base = game.price.base_cents.unwrap_or(cur).max(cur);
                    base_total_cents = base_total_cents.saturating_add(base);
                    if base > cur {
                        savings_cents = savings_cents.saturating_add(base - cur);
                    }
                }
            }
        }

        let (
            btn_back,
            page_title,
            count_lbl,
            base_total_lbl,
            pay_lbl,
            save_lbl,
            within_lbl,
            over_lbl,
            btn_clear,
            col_game,
            col_verdict,
            col_record,
            col_price,
            col_action,
            empty_title,
            empty_sub,
        ) = match lang {
            AppLanguage::PtBr => (
                "← Voltar para Waitlist",
                "CARRINHO DE COMPRAS",
                if count == 1 {
                    "1 jogo selecionado".to_string()
                } else {
                    format!("{} jogos selecionados", count)
                },
                "Valor total",
                "A pagar",
                "Economia",
                "Cabe no orçamento ✓",
                "Acima do orçamento",
                "Limpar carrinho",
                "JOGO",
                "VEREDITO",
                "RECORDE",
                "PREÇO",
                "AÇÃO",
                "Seu carrinho está vazio",
                "Clique no ícone de carrinho nos cards da Waitlist para planejar sua compra.",
            ),
            AppLanguage::EsEs => (
                "← Volver a Waitlist",
                "CARRITO DE COMPRAS",
                format!("{} juegos seleccionados", count),
                "Valor total",
                "A pagar",
                "Ahorro",
                "Dentro del presupuesto ✓",
                "Supera el presupuesto",
                "Vaciar carrito",
                "JUEGO",
                "VEREDICTO",
                "RÉCORD",
                "PRECIO",
                "ACCIÓN",
                "Tu carrito está vacío",
                "Pulsa el icono de carrito en las tarjetas de la Waitlist para planificar tu compra.",
            ),
            AppLanguage::JaJp => (
                "← Waitlistに戻る",
                "購入カート",
                format!("{}件のゲームを選択中", count),
                "定価合計",
                "お支払い",
                "割引額",
                "予算内 ✓",
                "予算オーバー",
                "カートを空にする",
                "ゲーム",
                "買い時判定",
                "最安値記録",
                "価格",
                "操作",
                "カートは空です",
                "Waitlistのカードにあるカートアイコンを押して購入プランに追加できます。",
            ),
            _ => (
                "← Back to Waitlist",
                "SHOPPING CART",
                if count == 1 {
                    "1 game selected".to_string()
                } else {
                    format!("{} games selected", count)
                },
                "Full value",
                "To pay",
                "You save",
                "Within budget ✓",
                "Over budget",
                "Clear cart",
                "GAME",
                "VERDICT",
                "ALL-TIME LOW",
                "PRICE",
                "ACTION",
                "Your cart is empty",
                "Click the cart icon on any Waitlist card to plan your next Steam purchase.",
            ),
        };

        let budget_badge = max_budget.map(|b| {
            if total_cents <= b {
                (true, within_lbl.to_string())
            } else {
                (
                    false,
                    format!("{} (+{})", over_lbl, currency.format_cents(total_cents - b)),
                )
            }
        });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            // Top Summary & Navigation Bar (responsive wrap)
            .child(
                div()
                    .w_full()
                    .p(px(14.0))
                    .bg(rgb(STEAM_SUBHEADER))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(14.0))
                            .min_w_0()
                            .child(
                                div()
                                    .id("btn-cart-back")
                                    .h(px(32.0))
                                    .px(px(12.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(rgb(STEAM_BTN_SEC))
                                    .hover(|s| {
                                        s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                            .text_color(rgb(STEAM_TEXT))
                                    })
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(STEAM_TEXT_SEC))
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.active_page = ActivePage::Waitlist;
                                        cx.notify();
                                    }))
                                    .child(btn_back),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(7.0))
                                            .child(
                                                svg()
                                                    .path("icons/cart.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(STEAM_SALE_LIME)),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_TEXT))
                                                    .child(page_title),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .child(count_lbl),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(14.0))
                            .when(count > 0, |row| {
                                row.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_end()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(base_total_lbl),
                                        )
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                .when(savings_cents > 0, |t| t.line_through())
                                                .child(currency.format_cents(base_total_cents)),
                                        ),
                                )
                                .child(div().w(px(1.0)).h(px(26.0)).bg(rgb(0x2a3748)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_end()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(pay_lbl),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_SALE_LIME))
                                                .child(currency.format_cents(total_cents)),
                                        ),
                                )
                                .child(div().w(px(1.0)).h(px(26.0)).bg(rgb(0x2a3748)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_end()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(save_lbl),
                                        )
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(if savings_cents > 0 {
                                                    rgb(STEAM_BLUE)
                                                } else {
                                                    rgb(STEAM_TEXT_MUTED)
                                                })
                                                .child(currency.format_cents(savings_cents)),
                                        ),
                                )
                                .when_some(budget_badge, |r, (fits, text)| {
                                    r.child(
                                        div()
                                            .px(px(9.0))
                                            .py(px(4.0))
                                            
                                            .bg(if fits {
                                                rgba(0x4c6b2244)
                                            } else {
                                                rgba(0xc93b4633)
                                            })
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(if fits {
                                                rgb(STEAM_SALE_LIME)
                                            } else {
                                                rgb(0xff9e9e)
                                            })
                                            .child(text),
                                    )
                                })
                                .child(
                                    div()
                                        .id("btn-cart-clear-all")
                                        .h(px(32.0))
                                        .px(px(12.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .bg(rgb(STEAM_DANGER_BG))
                                        .hover(|s| s.bg(rgb(STEAM_DANGER_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xffb4b4))
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.clear_planned_games(cx);
                                        }))
                                        .child(btn_clear),
                                )
                            }),
                    ),
            )
            // Table or Empty State
            .child(if planned_games.is_empty() {
                div()
                    .w_full()
                    .py(px(72.0))
                    
                    .bg(rgb(STEAM_SUBHEADER))
                    .border_1()
                    .border_color(rgb(0x233547))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .child(
                        svg()
                            .path("icons/cart.svg")
                            .size(px(32.0))
                            .text_color(rgb(STEAM_TEXT_MUTED)),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(STEAM_TEXT_SEC))
                            .child(empty_title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(STEAM_TEXT_MUTED))
                            .child(empty_sub),
                    )
                    .into_any_element()
            } else {
                div()
                    .w_full()
                    .bg(rgb(STEAM_CARD_BG))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    // Compact Table Header
                    .child(
                        div()
                            .w_full()
                            .px(px(14.0))
                            .py(px(8.0))
                            .bg(rgb(STEAM_TOPBAR))
                            .border_b_1()
                            .border_color(rgb(0x233547))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(col_game),
                            )
                            .child(
                                div()
                                    .w(px(90.0))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(col_verdict),
                            )
                            .child(
                                div()
                                    .w(px(155.0))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(col_record),
                            )
                            .child(
                                div()
                                    .w(px(155.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(col_price),
                            )
                            .child(
                                div()
                                    .w(px(176.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(col_action),
                            ),
                    )
                    // Compact Table Rows (1 game per row)
                    .children(planned_games.into_iter().enumerate().map(|(idx, game)| {
                        let appid = game.appid;
                        let is_checked = self.checked_cart_appids.contains(&appid);
                        let hist_low = game
                            .price
                            .display_historical_low(currency, usd_rate)
                            .unwrap_or_else(|| "—".to_string());
                        let verdict = game.purchase_verdict(usd_rate);
                        let ext_deal = game
                            .price
                            .cheaper_external_deal(usd_rate)
                            .map(|(s, _c, d)| (s.to_string(), d.to_string()));
                        let row_bg_hex: u32 = if idx % 2 == 0 {
                            STEAM_CARD_BG
                        } else {
                            0x192534
                        };
                        let row_bg = rgb(row_bg_hex);

                        let verdict_el = match verdict {
                            Some(v @ PurchaseVerdict::BuyNow) => div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .bg(rgba(0x10d99626))
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(STEAM_TARGET_MINT))
                                .child(v.label(lang))
                                .into_any_element(),
                            Some(v @ PurchaseVerdict::GoodDeal) => div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .bg(rgba(0x66c0f422))
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(STEAM_BLUE))
                                .child(v.label(lang))
                                .into_any_element(),
                            Some(v @ PurchaseVerdict::Wait) => div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .bg(rgba(0xf5c51822))
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(STEAM_STAR_GOLD))
                                .child(v.label(lang))
                                .into_any_element(),
                            None => div()
                                .text_xs()
                                .text_color(rgb(STEAM_TEXT_MUTED))
                                .child("—")
                                .into_any_element(),
                        };

                        let thumb_el = if let Some(ref path) = game.cover_path {
                            div()
                                .w(px(76.0))
                                .h(px(36.0))
                                .flex_shrink_0()
                                
                                .overflow_hidden()
                                .bg(rgb(STEAM_INPUT_BG))
                                .child(
                                    img(path.clone())
                                        .w(px(76.0))
                                        .h(px(36.0))
                                        .object_fit(ObjectFit::Cover),
                                )
                                .into_any_element()
                        } else {
                            div()
                                .w(px(76.0))
                                .h(px(36.0))
                                .flex_shrink_0()
                                
                                .bg(rgb(STEAM_INPUT_BG))
                                .border_1()
                                .border_color(rgb(STEAM_BORDER))
                                .into_any_element()
                        };

                        div()
                            .id(SharedString::from(format!("cart-row-{}", appid)))
                            .w_full()
                            .px(px(14.0))
                            .py(px(8.0))
                            .bg(row_bg)
                            .when(is_checked, |row| row.opacity(0.42))
                            .hover(|s| s.bg(rgb(STEAM_CARD_HOVER)))
                            .cursor_pointer()
                            .border_b_1()
                            .border_color(rgb(0x213244))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.toggle_cart_checked(appid, cx);
                            }))
                            // Col 1: Cover + Title (ping-pong marquee; strikethrough when marked as bought)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(200.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(thumb_el)
                                    .child(if is_checked {
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .line_through()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .child(game.display_name())
                                            .into_any_element()
                                    } else {
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(marquee_text(
                                                game.display_name(),
                                                px(14.0),
                                                px(20.0),
                                                FontWeight::SEMIBOLD,
                                                STEAM_TEXT,
                                                row_bg_hex,
                                            ))
                                            .into_any_element()
                                    }),
                            )
                            // Col 2: Verdict
                            .child(
                                div()
                                    .w(px(90.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .child(verdict_el),
                            )
                            // Col 3: Historical Low
                            .child(
                                div()
                                    .w(px(155.0))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(rgb(STEAM_TEXT_SEC))
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .whitespace_nowrap()
                                    .child(hist_low),
                            )
                            // Col 4: Standard Clean Price (final price bold in status color)
                            .child({
                                let on_sale = game.price.is_on_sale();
                                let base_price = game.price.display_base_price(lang, currency);
                                let current_price = game.price.display_current_price(lang, currency);
                                let is_new_rec = game.price.is_new_historical_record(usd_rate);
                                let is_best = game.price.is_at_historical_low(usd_rate);
                                let price_color = if is_new_rec {
                                    rgb(STEAM_STAR_GOLD)
                                } else if is_best {
                                    rgb(STEAM_BLUE)
                                } else if on_sale {
                                    rgb(STEAM_SALE_LIME)
                                } else {
                                    rgb(STEAM_TEXT)
                                };

                                div()
                                    .w(px(155.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .justify_center()
                                    .when(on_sale, |col| {
                                        col.child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(5.0))
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(price_color)
                                                        .child(format!(
                                                            "-{}%",
                                                            game.price.discount_percent
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(rgb(STEAM_PRICE_STRIKE))
                                                        .line_through()
                                                        .child(base_price),
                                                ),
                                        )
                                    })
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(price_color)
                                            .child(current_price),
                                    )
                            })
                            // Col 5: Cheaper External Store (if any) + 1:1 Steam Logo Button + Remove
                            .child(
                                div()
                                    .w(px(176.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_end()
                                    .gap(px(6.0))
                                    .when_some(ext_deal, |row, (store, deal_id)| {
                                        row.child(
                                            div()
                                                .id(SharedString::from(format!(
                                                    "cart-ext-{}",
                                                    appid
                                                )))
                                                .h(px(28.0))
                                                .px(px(9.0))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(4.0))
                                                .bg(rgba(0x10d9961f))
                                                .hover(|s| s.bg(rgba(0x10d99638)))
                                                .cursor_pointer()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(STEAM_TARGET_MINT))
                                                .on_click(move |_ev, _w, cx| {
                                                    cx.stop_propagation();
                                                    cx.open_url(&format!(
                                                        "https://www.cheapshark.com/redirect?dealID={}",
                                                        deal_id
                                                    ));
                                                })
                                                .child(format!("↗ {}", store)),
                                        )
                                    })
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("cart-open-{}", appid)))
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .bg(rgb(STEAM_BTN_SEC))
                                            .hover(|s| s.bg(rgb(STEAM_BLUE_BTN)))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                cx.stop_propagation();
                                                this.open_game_in_steam(appid, cx);
                                            }))
                                            .child(
                                                svg()
                                                    .path("icons/steam.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(STEAM_TEXT)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("cart-rm-{}", appid)))
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .bg(rgba(0xffffff0a))
                                            .hover(|s| {
                                                s.bg(rgb(STEAM_DANGER_BG))
                                                    .text_color(rgb(0xffb4b4))
                                            })
                                            .cursor_pointer()
                                            .text_sm()
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                cx.stop_propagation();
                                                this.toggle_planned_game(appid, cx);
                                            }))
                                            .child("×"),
                                    ),
                            )
                    }))
                    .into_any_element()
            })
    }

    /// Instant local search input for filtering games already in your Waitlist.
    fn render_list_filter_box(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let is_focused = self.list_filter_input.focus.is_focused(window);
        let is_empty = self.list_filter_input.value.is_empty();

        let placeholder = match lang {
            AppLanguage::PtBr => "Pesquisar na sua Waitlist...",
            AppLanguage::EsEs => "Buscar en tu Waitlist...",
            AppLanguage::JaJp => "Waitlist内を検索...",
            _ => "Search your Waitlist...",
        };

        div()
            .id("waitlist-filter-input")
            .flex_1()
            .min_w_0()
            .h(px(34.0))
            .px(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            
            .bg(rgb(STEAM_INPUT_BG))
            .border_1()
            .border_color(if is_focused {
                rgb(STEAM_BLUE)
            } else {
                rgb(STEAM_BORDER)
            })
            .hover(|s| {
                s.border_color(if is_focused {
                    rgb(STEAM_BLUE)
                } else {
                    rgb(0x4b7496)
                })
            })
            .cursor_text()
            .track_focus(&self.list_filter_input.focus)
            .on_key_down(cx.listener(Self::on_list_filter_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev, window, cx| {
                    cx.stop_propagation();
                    this.open_menu = OpenMenu::None;
                    window.focus(&this.list_filter_input.focus);
                    this.list_filter_input.handle_mouse_down(ev);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev, _window, cx| {
                if this.list_filter_input.handle_mouse_move(ev) {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, _window, _cx| {
                    this.list_filter_input.handle_mouse_up();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _ev, _window, _cx| {
                    this.list_filter_input.handle_mouse_up();
                }),
            )
            .child(
                svg()
                    .path("icons/search.svg")
                    .size(px(14.0))
                    .flex_shrink_0()
                    .text_color(rgb(STEAM_TEXT_MUTED)),
            )
            .child(self.list_filter_input.render_canvas(placeholder, is_focused))
            .when(!is_empty, |el| {
                el.child(
                    div()
                        .id("btn-clear-list-filter")
                        .w(px(18.0))
                        .h(px(18.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        
                        .bg(rgb(STEAM_BTN_SEC))
                        .hover(|s| s.bg(rgb(STEAM_BTN_SEC_HOVER)).text_color(rgb(STEAM_TEXT)))
                        .cursor_pointer()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(STEAM_TEXT_SEC))
                        .on_click(cx.listener(|this, _ev, window, cx| {
                            cx.stop_propagation();
                            this.list_filter_input.clear();
                            window.focus(&this.list_filter_input.focus);
                            cx.notify();
                        }))
                        .child("×"),
                )
            })
    }

    /// Dedicated Steam-styled modal for searching Steam Store to add or remove games.
    fn render_add_game_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let is_focused = self.steam_search_input.focus.is_focused(window);
        let is_empty = self.steam_search_input.value.is_empty();
        let results = self.search_results.clone();
        let is_searching = self.is_searching;
        let query_too_short = self.steam_search_input.value.trim().len() < 2;
        let existing_ids: Vec<u64> = self.state.games.iter().map(|g| g.appid).collect();

        let (title, placeholder, hint_msg, empty_msg, add_lbl, remove_lbl, btn_close) = match lang {
            AppLanguage::PtBr => (
                "ADICIONAR OU REMOVER JOGOS",
                "Digite o nome do jogo na Steam...",
                "Digite pelo menos 2 letras para buscar direto na loja da Steam.",
                "Nenhum jogo encontrado na Steam.",
                "+ Adicionar",
                "Remover",
                "Concluir",
            ),
            AppLanguage::EsEs => (
                "AÑADIR O ELIMINAR JUEGOS",
                "Escribe el nombre del juego en Steam...",
                "Escribe al menos 2 letras para buscar directamente en Steam.",
                "No se encontraron juegos en Steam.",
                "+ Añadir",
                "Eliminar",
                "Cerrar",
            ),
            AppLanguage::JaJp => (
                "ゲームの追加・削除",
                "Steamのゲーム名を入力...",
                "2文字以上入力するとSteamストアから検索します。",
                "Steamでゲームが見つかりませんでした。",
                "+ 追加",
                "削除",
                "閉じる",
            ),
            _ => (
                "ADD OR REMOVE GAMES",
                "Type a game name on Steam...",
                "Type at least 2 characters to search directly on the Steam Store.",
                "No games found on Steam.",
                "+ Add",
                "Remove",
                "Done",
            ),
        };

        deferred(
            div()
                .id("add-game-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_close_add_game_modal))
                .child(
                    div()
                        .id("add-game-modal-dialog")
                        .w(px(540.0))
                        .max_h(relative(0.88))
                        .flex()
                        .flex_col()
                        
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).bg(rgb(STEAM_BLUE)))
                        // Header
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .bg(rgb(STEAM_TOPBAR))
                                .border_b_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .id("btn-close-add-modal")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_close_add_game_modal))
                                        .child("×"),
                                ),
                        )
                        // Body: Search input + results list
                        .child(
                            div()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .id("steam-store-search-input")
                                        .w_full()
                                        .h(px(38.0))
                                        .px(px(12.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        
                                        .bg(rgb(STEAM_INPUT_BG))
                                        .border_1()
                                        .border_color(if is_focused {
                                            rgb(STEAM_BLUE)
                                        } else {
                                            rgb(STEAM_BORDER)
                                        })
                                        .cursor_text()
                                        .track_focus(&self.steam_search_input.focus)
                                        .on_key_down(cx.listener(Self::on_steam_search_key_down))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, ev, window, cx| {
                                                cx.stop_propagation();
                                                window.focus(&this.steam_search_input.focus);
                                                this.steam_search_input.handle_mouse_down(ev);
                                                cx.notify();
                                            }),
                                        )
                                        .on_mouse_move(cx.listener(|this, ev, _w, cx| {
                                            if this.steam_search_input.handle_mouse_move(ev) {
                                                cx.notify();
                                            }
                                        }))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _w, _cx| {
                                                this.steam_search_input.handle_mouse_up();
                                            }),
                                        )
                                        .on_mouse_up_out(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _w, _cx| {
                                                this.steam_search_input.handle_mouse_up();
                                            }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_BLUE))
                                                .child("⌕"),
                                        )
                                        .child(
                                            self.steam_search_input
                                                .render_canvas(placeholder, is_focused),
                                        )
                                        .when(!is_empty, |el| {
                                            el.child(
                                                div()
                                                    .id("btn-clear-steam-search")
                                                    .w(px(20.0))
                                                    .h(px(20.0))
                                                    .flex_shrink_0()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    
                                                    .hover(|s| {
                                                        s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                            .text_color(rgb(STEAM_TEXT))
                                                    })
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                                    .on_click(cx.listener(
                                                        |this, _ev, window, cx| {
                                                            cx.stop_propagation();
                                                            this.steam_search_input.clear();
                                                            this.search_results.clear();
                                                            this.is_searching = false;
                                                            window.focus(
                                                                &this.steam_search_input.focus,
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child("×"),
                                            )
                                        }),
                                )
                                // Results container
                                .child(
                                    div()
                                        .w_full()
                                        .min_h(px(220.0))
                                        .max_h(px(320.0))
                                        
                                        .bg(rgb(STEAM_SUBHEADER))
                                        .border_1()
                                        .border_color(rgb(0x233547))
                                        .overflow_hidden()
                                        .flex()
                                        .flex_col()
                                        .child(if is_searching {
                                            div()
                                                .p(px(14.0))
                                                .flex()
                                                .flex_col()
                                                .gap(px(10.0))
                                                .child(shimmer_block(
                                                    "srch-skel-1",
                                                    relative(0.68).into(),
                                                    px(16.0),
                                                    true,
                                                ))
                                                .child(shimmer_block(
                                                    "srch-skel-2",
                                                    relative(0.52).into(),
                                                    px(16.0),
                                                    true,
                                                ))
                                                .child(shimmer_block(
                                                    "srch-skel-3",
                                                    relative(0.75).into(),
                                                    px(16.0),
                                                    true,
                                                ))
                                                .child(shimmer_block(
                                                    "srch-skel-4",
                                                    relative(0.60).into(),
                                                    px(16.0),
                                                    true,
                                                ))
                                                .into_any_element()
                                        } else if query_too_short {
                                            div()
                                                .flex_1()
                                                .p(px(24.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(hint_msg)
                                                .into_any_element()
                                        } else if results.is_empty() {
                                            div()
                                                .flex_1()
                                                .p(px(24.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(empty_msg)
                                                .into_any_element()
                                        } else {
                                            div()
                                                .id("add-game-results-scroll")
                                                .flex_1()
                                                .overflow_y_scroll()
                                                .flex()
                                                .flex_col()
                                                .children(results.into_iter().enumerate().map(
                                                    |(idx, item)| {
                                                        let already_added =
                                                            existing_ids.contains(&item.appid);
                                                        let appid = item.appid;
                                                        let price_txt = item
                                                            .price_formatted
                                                            .clone()
                                                            .unwrap_or_else(|| "—".to_string());
                                                        let item_clone = item.clone();

                                                        div()
                                                            .id(SharedString::from(format!(
                                                                "search-res-{}",
                                                                idx
                                                            )))
                                                            .px(px(14.0))
                                                            .py(px(10.0))
                                                            .border_b_1()
                                                            .border_color(rgb(0x1f2d3d))
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap(px(10.0))
                                                            .hover(|s| s.bg(rgb(0x1d2d3f)))
                                                            .child(
                                                                div()
                                                                    .flex_1()
                                                                    .min_w_0()
                                                                    .text_xs()
                                                                    .font_weight(FontWeight::MEDIUM)
                                                                    .text_color(rgb(STEAM_TEXT))
                                                                    .overflow_hidden()
                                                                    .text_ellipsis()
                                                                    .whitespace_nowrap()
                                                                    .child(item.name),
                                                            )
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .gap(px(10.0))
                                                                    .flex_shrink_0()
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .text_color(rgb(
                                                                                STEAM_PRICE_NORMAL,
                                                                            ))
                                                                            .child(price_txt),
                                                                    )
                                                                    .child(if already_added {
                                                                        div()
                                                                            .id(SharedString::from(
                                                                                format!(
                                                                                    "modal-rm-{}",
                                                                                    appid
                                                                                ),
                                                                            ))
                                                                            .px(px(9.0))
                                                                            .py(px(4.0))
                                                                            
                                                                            .bg(rgb(STEAM_DANGER_BG))
                                                                            .hover(|s| {
                                                                                s.bg(rgb(
                                                                                    STEAM_DANGER_HOVER,
                                                                                ))
                                                                            })
                                                                            .cursor_pointer()
                                                                            .text_xs()
                                                                            .font_weight(
                                                                                FontWeight::SEMIBOLD,
                                                                            )
                                                                            .text_color(rgb(
                                                                                0xffb4b4,
                                                                            ))
                                                                            .on_click(cx.listener(
                                                                                move |this,
                                                                                      _ev,
                                                                                      _w,
                                                                                      cx| {
                                                                                    cx.stop_propagation();
                                                                                    this.remove_single_game(appid, cx);
                                                                                },
                                                                            ))
                                                                            .child(remove_lbl)
                                                                            .into_any_element()
                                                                    } else {
                                                                        div()
                                                                            .id(SharedString::from(
                                                                                format!(
                                                                                    "modal-add-{}",
                                                                                    appid
                                                                                ),
                                                                            ))
                                                                            .px(px(9.0))
                                                                            .py(px(4.0))
                                                                            
                                                                            .bg(rgb(STEAM_GREEN_BTN))
                                                                            .hover(|s| {
                                                                                s.bg(rgb(
                                                                                    STEAM_GREEN_BTN_HOVER,
                                                                                ))
                                                                            })
                                                                            .cursor_pointer()
                                                                            .text_xs()
                                                                            .font_weight(
                                                                                FontWeight::SEMIBOLD,
                                                                            )
                                                                            .text_color(rgb(
                                                                                0xd2efa9,
                                                                            ))
                                                                            .on_click(cx.listener(
                                                                                move |this,
                                                                                      _ev,
                                                                                      _w,
                                                                                      cx| {
                                                                                    cx.stop_propagation();
                                                                                    this.add_single_game(item_clone.clone(), cx);
                                                                                },
                                                                            ))
                                                                            .child(add_lbl)
                                                                            .into_any_element()
                                                                    }),
                                                            )
                                                    },
                                                ))
                                                .into_any_element()
                                        }),
                                ),
                        )
                        // Footer
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_t_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .child(
                                    div()
                                        .id("btn-add-modal-done")
                                        .h(px(34.0))
                                        .px(px(18.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_BLUE_BTN))
                                        .hover(|s| s.bg(rgb(STEAM_BLUE_BTN_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .on_click(cx.listener(Self::on_close_add_game_modal))
                                        .child(btn_close),
                                ),
                        )
                        .with_animation(
                            "add-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "add-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(10)
    }

    fn render_language_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.lang();
        let is_open = self.open_menu == OpenMenu::Language;

        div()
            .relative()
            .child(
                div()
                    .id("btn-lang-dropdown")
                    .px(px(8.0))
                    .py(px(5.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .bg(if is_open { rgb(0x263445) } else { rgb(STEAM_TOPBAR) })
                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(STEAM_TEXT_SEC))
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::Language {
                            OpenMenu::None
                        } else {
                            OpenMenu::Language
                        };
                        cx.notify();
                    }))
                    .child(current.short_code()),
            )
            .when(is_open, |el| {
                el.child(
                    deferred(
                        div()
                            .id("lang-dropdown-menu")
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .absolute()
                            .top(px(30.0))
                            .right_0()
                            .w(px(160.0))
                            .py(px(6.0))
                            .bg(rgb(0x232d3b))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .children(AppLanguage::ALL.into_iter().enumerate().map(|(idx, opt)| {
                                let selected = opt == current;
                                div()
                                    .id(SharedString::from(format!("lang-opt-{}", idx)))
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .bg(if selected { rgb(0x2a475e) } else { rgb(0x232d3b) })
                                    .hover(|s| s.bg(rgb(0x325673)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        this.set_language(opt, cx);
                                    }))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(if selected {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(if selected {
                                                rgb(STEAM_TEXT)
                                            } else {
                                                rgb(STEAM_TEXT_SEC)
                                            })
                                            .child(opt.label()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(if selected {
                                                rgb(STEAM_BLUE)
                                            } else {
                                                rgb(STEAM_TEXT_MUTED)
                                            })
                                            .child(opt.short_code()),
                                    )
                            }))
                            .with_animation(
                                "lang-menu-anim",
                                Animation::new(Duration::from_millis(130)),
                                |el, delta| el.opacity(delta),
                            ),
                    )
                    .with_priority(3),
                )
            })
    }

    fn render_currency_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.currency();
        let is_open = self.open_menu == OpenMenu::Currency;

        div()
            .relative()
            .child(
                div()
                    .id("btn-currency-dropdown")
                    .px(px(8.0))
                    .py(px(5.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .bg(if is_open { rgb(0x263445) } else { rgb(STEAM_TOPBAR) })
                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(STEAM_TEXT_SEC))
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::Currency {
                            OpenMenu::None
                        } else {
                            OpenMenu::Currency
                        };
                        cx.notify();
                    }))
                    .child(format!("{} {}", current.flag(), current.code())),
            )
            .when(is_open, |el| {
                el.child(
                    deferred(
                        div()
                            .id("currency-dropdown-menu")
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .absolute()
                            .top(px(30.0))
                            .right_0()
                            .w(px(210.0))
                            .py(px(6.0))
                            .bg(rgb(0x232d3b))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .children(StoreCurrency::ALL.into_iter().enumerate().map(|(idx, opt)| {
                                let selected = opt == current;
                                div()
                                    .id(SharedString::from(format!("curr-opt-{}", idx)))
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .bg(if selected { rgb(0x2a475e) } else { rgb(0x232d3b) })
                                    .hover(|s| s.bg(rgb(0x325673)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        this.set_currency(opt, cx);
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(div().text_sm().child(opt.flag()))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(if selected {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::NORMAL
                                                    })
                                                    .text_color(if selected {
                                                        rgb(STEAM_TEXT)
                                                    } else {
                                                        rgb(STEAM_TEXT_SEC)
                                                    })
                                                    .child(opt.label()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(if selected {
                                                rgb(STEAM_BLUE)
                                            } else {
                                                rgb(STEAM_TEXT_MUTED)
                                            })
                                            .child(opt.code()),
                                    )
                            }))
                            .with_animation(
                                "curr-menu-anim",
                                Animation::new(Duration::from_millis(130)),
                                |el, delta| el.opacity(delta),
                            ),
                    )
                    .with_priority(3),
                )
            })
    }

    fn render_filter_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let total = self.state.games.len();
        let favs = self.state.favorite_count();
        let on_sale = self.state.on_sale_count();
        let new_rec = self.state.new_record_count();
        let hist_low = self.state.historical_low_count();
        let discount50 = self.state.deep_discount_count();
        let discount75 = self.state.excellent_discount_count();
        let manual = self.state.manual_count();
        let free = self.state.free_count();
        let is_open = self.open_menu == OpenMenu::Filter;
        let active_filter = self.filter;

        let options: [(FilterMode, usize, Option<u32>); 9] = [
            (FilterMode::All, total, None),
            (FilterMode::Favorites, favs, Some(STEAM_STAR_GOLD)),
            (FilterMode::OnSaleOnly, on_sale, Some(STEAM_SALE_LIME)),
            (FilterMode::NewRecord, new_rec, Some(STEAM_STAR_GOLD)),
            (FilterMode::HistoricalLow, hist_low, Some(STEAM_BLUE)),
            (FilterMode::DeepDiscount50, discount50, Some(STEAM_SALE_LIME)),
            (FilterMode::ExcellentDiscount75, discount75, Some(STEAM_SALE_LIME)),
            (FilterMode::ManualOnly, manual, Some(STEAM_TEXT_SEC)),
            (FilterMode::FreeOnly, free, Some(STEAM_BLUE)),
        ];

        div()
            .relative()
            .child(
                div()
                    .id("btn-filter-dropdown")
                    .h(px(34.0))
                    .px(px(11.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    
                    .bg(if active_filter != FilterMode::All || is_open {
                        rgb(0x2a475e)
                    } else {
                        rgb(0x1f3145)
                    })
                    .hover(|s| s.bg(rgb(0x2e4c66)))
                    .cursor_pointer()
                    .text_xs()
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::Filter {
                            OpenMenu::None
                        } else {
                            OpenMenu::Filter
                        };
                        cx.notify();
                    }))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if active_filter != FilterMode::All {
                                rgb(STEAM_TEXT)
                            } else {
                                rgb(STEAM_TEXT_SEC)
                            })
                            .child(active_filter.label(lang)),
                    ),
            )
            .when(is_open, |el| {
                el.child(
                    deferred(
                        div()
                            .id("filter-dropdown-menu")
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .absolute()
                            .top(px(38.0))
                            .right_0()
                            .w(px(245.0))
                            .py(px(6.0))
                            
                            .bg(rgb(0x232d3b))
                            .border_1()
                            .border_color(rgb(0x3d5c78))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .children(options.into_iter().enumerate().map(|(idx, (mode, count, _accent))| {
                                let selected = active_filter == mode;
                                div()
                                    .id(SharedString::from(format!("filter-opt-{}", idx)))
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .bg(if selected { rgb(0x2a475e) } else { rgb(0x232d3b) })
                                    .hover(|s| s.bg(rgb(0x325673)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        this.filter = mode;
                                        this.open_menu = OpenMenu::None;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .w(px(12.0))
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_BLUE))
                                                    .child(if selected { "✓" } else { "" }),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(if selected {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::NORMAL
                                                    })
                                                    .text_color(if selected {
                                                        rgb(STEAM_TEXT)
                                                    } else {
                                                        rgb(STEAM_TEXT_SEC)
                                                    })
                                                    .child(mode.label(lang)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.0))
                                            
                                            .bg(rgb(STEAM_TOPBAR))
                                            .text_xs()
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .child(count.to_string()),
                                    )
                            }))
                            .with_animation(
                                "filter-menu-anim",
                                Animation::new(Duration::from_millis(130)),
                                |el, delta| el.opacity(delta),
                            ),
                    )
                    .with_priority(2),
                )
            })
    }

    fn render_sort_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let is_open = self.open_menu == OpenMenu::Sort;
        let active_sort = self.sort;
        let options = [
            SortMode::WishlistOrder,
            SortMode::NameAsc,
            SortMode::NameDesc,
            SortMode::LowestPrice,
            SortMode::HighestPrice,
            SortMode::BiggestDiscount,
            SortMode::BestEverFirst,
        ];
        let sort_prefix = match lang {
            AppLanguage::PtBr => "Ordenar:",
            AppLanguage::EsEs => "Ordenar:",
            AppLanguage::JaJp => "並び替え:",
            _ => "Sort:",
        };

        div()
            .relative()
            .child(
                div()
                    .id("btn-sort-dropdown")
                    .h(px(34.0))
                    .px(px(11.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    
                    .bg(if active_sort != SortMode::WishlistOrder || is_open {
                        rgb(0x2a475e)
                    } else {
                        rgb(0x1f3145)
                    })
                    .hover(|s| s.bg(rgb(0x2e4c66)))
                    .cursor_pointer()
                    .text_xs()
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::Sort {
                            OpenMenu::None
                        } else {
                            OpenMenu::Sort
                        };
                        cx.notify();
                    }))
                    .child(div().text_color(rgb(STEAM_TEXT_MUTED)).child(sort_prefix))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(STEAM_TEXT))
                            .child(active_sort.label(lang)),
                    ),
            )
            .when(is_open, |el| {
                el.child(
                    deferred(
                        div()
                            .id("sort-dropdown-menu")
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .absolute()
                            .top(px(38.0))
                            .right_0()
                            .w(px(205.0))
                            .py(px(6.0))
                            
                            .bg(rgb(0x232d3b))
                            .border_1()
                            .border_color(rgb(0x3d5c78))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .children(options.into_iter().enumerate().map(|(idx, mode)| {
                                let selected = active_sort == mode;
                                div()
                                    .id(SharedString::from(format!("sort-opt-{}", idx)))
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .bg(if selected { rgb(0x2a475e) } else { rgb(0x232d3b) })
                                    .hover(|s| s.bg(rgb(0x325673)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        this.sort = mode;
                                        this.open_menu = OpenMenu::None;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w(px(12.0))
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(STEAM_BLUE))
                                            .child(if selected { "✓" } else { "" }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(if selected {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(if selected {
                                                rgb(STEAM_TEXT)
                                            } else {
                                                rgb(STEAM_TEXT_SEC)
                                            })
                                            .child(mode.label(lang)),
                                    )
                            }))
                            .with_animation(
                                "sort-menu-anim",
                                Animation::new(Duration::from_millis(130)),
                                |el, delta| el.opacity(delta),
                            ),
                    )
                    .with_priority(2),
                )
            })
    }

    /// Unified Refresh + Auto-refresh interval split button (`[ ATUALIZAR | 5m ]`).
    fn render_refresh_split_button(
        &self,
        lbl_refresh: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let is_open = self.open_menu == OpenMenu::AutoRefresh;
        let current = self.state.auto_refresh_minutes;
        let options: [(u64, &str); 5] = match lang {
            AppLanguage::PtBr => [
                (0, "Desligado"),
                (5, "A cada 5 min"),
                (10, "A cada 10 min"),
                (30, "A cada 30 min"),
                (60, "A cada 1 hora"),
            ],
            AppLanguage::EsEs => [
                (0, "Desactivado"),
                (5, "Cada 5 min"),
                (10, "Cada 10 min"),
                (30, "Cada 30 min"),
                (60, "Cada 1 hora"),
            ],
            AppLanguage::JaJp => [
                (0, "オフ"),
                (5, "5分ごと"),
                (10, "10分ごと"),
                (30, "30分ごと"),
                (60, "1時間ごと"),
            ],
            _ => [
                (0, "Off"),
                (5, "Every 5 min"),
                (10, "Every 10 min"),
                (30, "Every 30 min"),
                (60, "Every 1 hour"),
            ],
        };

        div()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .child(
                div()
                    .id("btn-refresh")
                    .h(px(34.0))
                    .px(px(13.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(STEAM_GREEN_BTN))
                    .hover(|s| s.bg(rgb(STEAM_GREEN_BTN_HOVER)))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xd2efa9))
                    .on_click(cx.listener(Self::on_refresh_click))
                    .child(lbl_refresh),
            )
            .child(div().w(px(1.0)).h(px(34.0)).bg(rgba(0x00000044)))
            .child(
                div()
                    .id("btn-auto-refresh")
                    .h(px(34.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if is_open {
                        rgb(STEAM_BTN_SEC_HOVER)
                    } else {
                        rgb(STEAM_BTN_SEC)
                    })
                    .hover(|s| s.bg(rgb(STEAM_BTN_SEC_HOVER)))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if current > 0 {
                        rgb(STEAM_TEXT)
                    } else {
                        rgb(STEAM_TEXT_MUTED)
                    })
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::AutoRefresh {
                            OpenMenu::None
                        } else {
                            OpenMenu::AutoRefresh
                        };
                        cx.notify();
                    }))
                    .child(format_interval_short(current)),
            )
            .when(is_open, |el| {
                el.child(
                    deferred(
                        div()
                            .id("auto-refresh-menu")
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .absolute()
                            .top(px(38.0))
                            .right_0()
                            .w(px(170.0))
                            .py(px(6.0))
                            
                            .bg(rgb(0x232d3b))
                            .border_1()
                            .border_color(rgb(0x3d5c78))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .children(options.into_iter().enumerate().map(|(idx, (mins, label))| {
                                let selected = current == mins;
                                div()
                                    .id(SharedString::from(format!("auto-opt-{}", idx)))
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .bg(if selected { rgb(0x2a475e) } else { rgb(0x232d3b) })
                                    .hover(|s| s.bg(rgb(0x325673)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        this.set_auto_refresh_minutes(mins, cx);
                                    }))
                                    .child(
                                        div()
                                            .w(px(12.0))
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(STEAM_BLUE))
                                            .child(if selected { "✓" } else { "" }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(if selected {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(if selected {
                                                rgb(STEAM_TEXT)
                                            } else {
                                                rgb(STEAM_TEXT_SEC)
                                            })
                                            .child(label),
                                    )
                            }))
                            .with_animation(
                                "auto-menu-anim",
                                Animation::new(Duration::from_millis(130)),
                                |el, delta| el.opacity(delta),
                            ),
                    )
                    .with_priority(2),
                )
            })
    }

    fn render_header(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let total = self.state.games.len();
        let last_updated = self.state.formatted_last_updated();
        let has_steam = !self.state.steam_id.is_empty();

        let summary_text = match lang {
            AppLanguage::PtBr => format!("{} jogos", total),
            AppLanguage::EsEs => format!("{} juegos", total),
            AppLanguage::JaJp => format!("{}件", total),
            _ => format!("{} games", total),
        };

        let (
            lbl_steam,
            lbl_add_game,
            lbl_refresh,
            lbl_stop,
            lbl_updated,
            lbl_clear_filter,
        ) = match lang {
            AppLanguage::PtBr => (
                if has_steam {
                    "● SINCRONIZADO"
                } else {
                    "SINCRONIZAR CONTA"
                },
                "+ ADICIONAR JOGO",
                "ATUALIZAR",
                "PARAR",
                "Atualizado",
                "✕ Limpar filtro",
            ),
            AppLanguage::EsEs => (
                if has_steam {
                    "● SINCRONIZADO"
                } else {
                    "SINCRONIZAR CUENTA"
                },
                "+ AÑADIR JUEGO",
                "ACTUALIZAR",
                "PARAR",
                "Actualizado",
                "✕ Quitar filtro",
            ),
            AppLanguage::JaJp => (
                if has_steam {
                    "● 同期済み"
                } else {
                    "アカウント同期"
                },
                "+ ゲーム追加",
                "更新",
                "停止",
                "最終更新",
                "✕ フィルター解除",
            ),
            _ => (
                if has_steam {
                    "● SYNCED"
                } else {
                    "SYNC ACCOUNT"
                },
                "+ ADD GAME",
                "REFRESH",
                "STOP",
                "Updated",
                "✕ Clear filter",
            ),
        };

        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(22.0))
                    .py(px(12.0))
                    .bg(rgb(STEAM_TOPBAR))
                    .border_b_1()
                    .border_color(rgb(0x212c3b))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    // Left: Transparent Waitlist vector logo mark + Waitlist text + subtle summary
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .id("brand-logo-home")
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        if this.active_page != ActivePage::Waitlist {
                                            this.active_page = ActivePage::Waitlist;
                                            cx.notify();
                                        }
                                    }))
                                    .child(
                                        div()
                                            .relative()
                                            .w(px(24.0))
                                            .h(px(24.0))
                                            .flex_shrink_0()
                                            .child(
                                                svg()
                                                    .path("icons/logo_w.svg")
                                                    .absolute()
                                                    .inset_0()
                                                    .size(px(24.0))
                                                    .text_color(rgb(STEAM_TEXT)),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/logo_arrow.svg")
                                                    .absolute()
                                                    .inset_0()
                                                    .size(px(24.0))
                                                    .text_color(rgb(STEAM_SALE_LIME)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(STEAM_TEXT))
                                            .child("Waitlist"),
                                    ),
                            )
                            .child(div().w(px(1.0)).h(px(14.0)).bg(rgb(0x2a3748)))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(summary_text),
                            ),
                    )
                    // Right: Language + Sync + icon-only Import/Export/Settings + Clear
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .child(self.render_language_dropdown(cx))
                            .child(self.render_currency_dropdown(cx))
                            .child(div().w(px(1.0)).h(px(12.0)).bg(rgb(0x2a3748)))
                            .child(if self.is_linking_steam || self.is_profile_loading {
                                div()
                                    .id("btn-open-steam-import")
                                    .h(px(30.0))
                                    .px(px(8.0))
                                    
                                    .bg(rgb(0x1f2d3d))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(shimmer_block(
                                        "hdr-avatar-skel",
                                        px(22.0).into(),
                                        px(22.0),
                                        true,
                                    ))
                                    .child(shimmer_block(
                                        "hdr-name-skel",
                                        px(76.0).into(),
                                        px(12.0),
                                        true,
                                    ))
                                    .into_any_element()
                            } else if has_steam {
                                let display_user = self
                                    .state
                                    .steam_persona_name
                                    .as_deref()
                                    .filter(|s| !s.trim().is_empty())
                                    .unwrap_or_else(|| lang.unknown_user_label())
                                    .to_string();
                                let avatar_path = self
                                    .state
                                    .steam_avatar_path
                                    .clone()
                                    .filter(|p| p.exists());

                                div()
                                    .id("btn-open-steam-import")
                                    .h(px(30.0))
                                    .pl(px(4.0))
                                    .pr(px(9.0))
                                    
                                    .bg(rgb(0x1f2d3d))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .hover(|s| s.bg(rgb(0x283c52)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(Self::on_open_steam_modal))
                                    .child(
                                        div()
                                            .relative()
                                            .w(px(22.0))
                                            .h(px(22.0))
                                            .flex_shrink_0()
                                            .child(if let Some(path) = avatar_path {
                                                div()
                                                    .w(px(22.0))
                                                    .h(px(22.0))
                                                    
                                                    .overflow_hidden()
                                                    .border_1()
                                                    .border_color(rgb(0x57cbde))
                                                    .child(
                                                        img(path)
                                                            .w_full()
                                                            .h_full()
                                                            .object_fit(ObjectFit::Cover),
                                                    )
                                                    .into_any_element()
                                            } else {
                                                div()
                                                    .w(px(22.0))
                                                    .h(px(22.0))
                                                    
                                                    .bg(rgb(0x2a475e))
                                                    .border_1()
                                                    .border_color(rgb(0x57cbde))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_TEXT))
                                                    .child("U")
                                                    .into_any_element()
                                            })
                                            .child(
                                                div()
                                                    .absolute()
                                                    .right(px(-2.0))
                                                    .bottom(px(-2.0))
                                                    .w(px(7.0))
                                                    .h(px(7.0))
                                                    .rounded_full()
                                                    .bg(rgb(STEAM_SALE_LIME))
                                                    .border_1()
                                                    .border_color(rgb(STEAM_TOPBAR)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .max_w(px(130.0))
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(STEAM_TEXT))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .child(display_user),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .child("▾"),
                                    )
                                    .into_any_element()
                            } else {
                                div()
                                    .id("btn-open-steam-import")
                                    .h(px(30.0))
                                    .px(px(11.0))
                                    
                                    .bg(rgba(0x1a9fff1f))
                                    .hover(|s| {
                                        s.bg(rgba(0x1a9fff38)).text_color(rgb(STEAM_TEXT))
                                    })
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(STEAM_BLUE))
                                    .on_click(cx.listener(Self::on_open_steam_modal))
                                    .child(lbl_steam)
                                    .into_any_element()
                            })
                            .child(div().w(px(1.0)).h(px(12.0)).bg(rgb(0x2a3748)))
                            .child({
                                let cart_count = self.planned_appids.len();
                                let cart_active = self.active_page == ActivePage::Cart;
                                let badge_label = if cart_count > 99 {
                                    "99+".to_string()
                                } else {
                                    cart_count.to_string()
                                };
                                div()
                                    .id("btn-toggle-cart-page")
                                    .relative()
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(if cart_active {
                                        rgb(0x263445)
                                    } else {
                                        rgb(STEAM_TOPBAR)
                                    })
                                    .hover(|s| s.bg(rgb(0x263445)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.open_menu = OpenMenu::None;
                                        this.active_page = if this.active_page == ActivePage::Cart {
                                            ActivePage::Waitlist
                                        } else {
                                            ActivePage::Cart
                                        };
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/cart.svg")
                                            .size(px(15.0))
                                            .text_color(if cart_active {
                                                rgb(STEAM_SALE_LIME)
                                            } else {
                                                rgb(STEAM_TEXT_SEC)
                                            }),
                                    )
                                    .when(cart_count > 0, |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .top(px(-2.0))
                                                .right(px(-3.0))
                                                .min_w(px(14.0))
                                                .h(px(14.0))
                                                .px(px(3.0))
                                                .rounded_full()
                                                .bg(rgb(STEAM_SALE_LIME))
                                                .border_1()
                                                .border_color(rgb(STEAM_TOPBAR))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_size(px(9.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(0x0f171e))
                                                .child(badge_label),
                                        )
                                    })
                            })
                            .child(
                                div()
                                    .id("btn-open-settings")
                                    .relative()
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(if self.active_page == ActivePage::Settings {
                                        rgb(0x263445)
                                    } else {
                                        rgb(STEAM_TOPBAR)
                                    })
                                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                                    .cursor_pointer()
                                    .text_color(if self.active_page == ActivePage::Settings {
                                        rgb(STEAM_BLUE)
                                    } else {
                                        rgb(STEAM_TEXT_SEC)
                                    })
                                    .on_click(cx.listener(Self::on_open_settings_modal))
                                    .child(
                                        svg()
                                            .path("icons/settings.svg")
                                            .size(px(15.0))
                                            .text_color(if self.active_page == ActivePage::Settings {
                                                rgb(STEAM_BLUE)
                                            } else {
                                                rgb(STEAM_TEXT_SEC)
                                            }),
                                    )
                                    .when(self.available_update.is_some(), |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .top(px(3.0))
                                                .right(px(3.0))
                                                .w(px(7.0))
                                                .h(px(7.0))
                                                .rounded_full()
                                                .bg(rgb(STEAM_SALE_LIME))
                                                .border_1()
                                                .border_color(rgb(STEAM_TOPBAR)),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id("btn-open-welcome-guide")
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    
                                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT_SEC))
                                    .on_click(cx.listener(Self::on_open_welcome_modal))
                                    .child("?"),
                            ),
                    ),
            )
            .when(self.active_page == ActivePage::Waitlist, |header| {
                header.child(
                    div()
                        .px(px(22.0))
                        .pt(px(14.0))
                        .pb(px(10.0))
                        .bg(rgb(STEAM_BG))
                        .border_b_1()
                        .border_color(rgb(0x233547))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(self.render_list_filter_box(window, cx))
                            .child(self.render_budget_box(window, cx))
                            .child(
                                div()
                                    .id("btn-open-add-game")
                                    .h(px(34.0))
                                    .px(px(12.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    
                                    .bg(rgb(STEAM_BLUE_BTN))
                                    .hover(|s| s.bg(rgb(STEAM_BLUE_BTN_HOVER)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT))
                                    .on_click(cx.listener(Self::on_open_add_game_modal))
                                    .child(lbl_add_game),
                            )
                            .child(self.render_filter_dropdown(cx))
                            .child(self.render_sort_dropdown(cx))
                            .child(self.render_refresh_split_button(lbl_refresh, cx))
                            .when(self.is_syncing, |el| {
                                el.child(
                                    div()
                                        .id("btn-stop")
                                        .h(px(34.0))
                                        .px(px(12.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_DANGER_BG))
                                        .border_1()
                                        .border_color(rgb(STEAM_DANGER_BORDER))
                                        .hover(|s| s.bg(rgb(STEAM_DANGER_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xffb4b4))
                                        .on_click(cx.listener(Self::on_stop_click))
                                        .child(lbl_stop),
                                )
                            }),
                    )
                    // Compact Meta Row (last updated + active filter reset + idle status)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .child(format!("{}: {}", lbl_updated, last_updated)),
                                    )
                                    .when(self.filter != FilterMode::All, |el| {
                                        el.child(
                                            div()
                                                .id("btn-reset-filter")
                                                .px(px(7.0))
                                                .py(px(1.0))
                                                
                                                .bg(rgba(0x66c0f41f))
                                                .hover(|s| s.bg(rgba(0x66c0f438)))
                                                .cursor_pointer()
                                                .text_xs()
                                                .text_color(rgb(STEAM_BLUE))
                                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                                    this.filter = FilterMode::All;
                                                    cx.notify();
                                                }))
                                                .child(lbl_clear_filter),
                                        )
                                    }),
                            )
                            .when(!self.is_syncing, |row| {
                                row.when_some(self.status_message.clone(), |el, msg| {
                                    el.child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .child(msg),
                                    )
                                })
                            }),
                    )
                    // Dedicated Sync Progress Card (only visible while syncing)
                    .when(self.is_syncing, |el| {
                        let ratio = if self.progress_total > 0 {
                            (self.progress_done as f32 / self.progress_total as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let pct = (ratio * 100.0).round() as u32;
                        let phase_label = self
                            .status_message
                            .clone()
                            .unwrap_or_else(|| match lang {
                                AppLanguage::PtBr => "Sincronizando...".to_string(),
                                AppLanguage::EsEs => "Sincronizando...".to_string(),
                                AppLanguage::JaJp => "同期中...".to_string(),
                                _ => "Syncing...".to_string(),
                            });

                        el.child(
                            div()
                                .w_full()
                                .px(px(12.0))
                                .py(px(9.0))
                                
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_1()
                                .border_color(rgb(0x28435c))
                                .flex()
                                .flex_col()
                                .gap(px(7.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(8.0))
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .w(px(7.0))
                                                        .h(px(7.0))
                                                        .flex_shrink_0()
                                                        .rounded_full()
                                                        .bg(rgb(STEAM_BLUE))
                                                        .with_animation(
                                                            "sync-pulse-dot",
                                                            Animation::new(Duration::from_millis(
                                                                900,
                                                            ))
                                                            .repeat(),
                                                            |dot, delta| {
                                                                let alpha = if delta < 0.5 {
                                                                    0.35 + delta * 1.3
                                                                } else {
                                                                    1.0 - (delta - 0.5) * 1.3
                                                                };
                                                                dot.opacity(alpha.clamp(0.3, 1.0))
                                                            },
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(rgb(STEAM_TEXT))
                                                        .overflow_hidden()
                                                        .text_ellipsis()
                                                        .whitespace_nowrap()
                                                        .child(phase_label),
                                                ),
                                        )
                                        .when(self.progress_total > 0, |row| {
                                            row.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_BLUE))
                                                    .child(format!("{}%", pct)),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(5.0))
                                        .rounded_full()
                                        .bg(rgb(STEAM_INPUT_BG))
                                        .overflow_hidden()
                                        .relative()
                                        .child(if self.progress_total > 0 {
                                            div()
                                                .h_full()
                                                .w(relative(ratio))
                                                .rounded_full()
                                                .bg(rgb(STEAM_BLUE))
                                                .relative()
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .absolute()
                                                        .top_0()
                                                        .bottom_0()
                                                        .w(relative(0.4))
                                                        .bg(rgba(0xffffff55))
                                                        .with_animation(
                                                            "progress-sheen",
                                                            Animation::new(Duration::from_millis(
                                                                1100,
                                                            ))
                                                            .repeat(),
                                                            |bar, delta| {
                                                                bar.left(relative(
                                                                    -0.4 + delta * 1.5,
                                                                ))
                                                            },
                                                        ),
                                                )
                                                .into_any_element()
                                        } else {
                                            div()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .w(relative(0.35))
                                                .rounded_full()
                                                .bg(rgb(STEAM_BLUE))
                                                .with_animation(
                                                    "progress-indeterminate",
                                                    Animation::new(Duration::from_millis(1200))
                                                        .repeat(),
                                                    |bar, delta| {
                                                        bar.left(relative(-0.35 + delta * 1.35))
                                                    },
                                                )
                                                .into_any_element()
                                        }),
                                ),
                        )
                    })
                    // Dedicated Rate-Limit Warning Banner (full text, amber accent, dismissible)
                    .when_some(self.rate_limit_notice.clone(), |el, notice| {
                        el.child(
                            div()
                                .w_full()
                                .px(px(12.0))
                                .py(px(8.0))
                                
                                .bg(rgba(0xf5c51814))
                                .border_1()
                                .border_l(px(3.0))
                                .border_color(rgba(0xf5c51866))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_STAR_GOLD))
                                                .child("⚠"),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .w_0()
                                                .min_w_0()
                                                .text_xs()
                                                .text_color(rgb(0xf6e3a1))
                                                .child(notice),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("btn-dismiss-rate-limit")
                                        .w(px(20.0))
                                        .h(px(20.0))
                                        .flex_shrink_0()
                                        
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|s| s.bg(rgba(0xf5c51828)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .text_color(rgb(STEAM_STAR_GOLD))
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.rate_limit_notice = None;
                                            cx.notify();
                                        }))
                                        .child("×"),
                                ),
                        )
                    })
                    // Error Banner (red left accent, wrapping text, dismissible)
                    .when_some(self.error_message.clone(), |el, err| {
                        el.child(
                            div()
                                .w_full()
                                .px(px(12.0))
                                .py(px(8.0))
                                
                                .bg(rgb(STEAM_DANGER_BG))
                                .border_1()
                                .border_l(px(3.0))
                                .border_color(rgb(STEAM_DANGER_BORDER))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .w_0()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(rgb(0xffd0d0))
                                        .child(err),
                                )
                                .child(
                                    div()
                                        .id("btn-dismiss-error")
                                        .w(px(20.0))
                                        .h(px(20.0))
                                        .flex_shrink_0()
                                        
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|s| s.bg(rgb(STEAM_DANGER_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .text_color(rgb(0xffb4b4))
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.error_message = None;
                                            cx.notify();
                                        }))
                                        .child("×"),
                                ),
                        )
                    }),
                )
            })
    }

    /// First-run Welcome & Quick Guide Modal (also reopenable via the `?` button in header).
    fn render_welcome_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();

        let (
            title,
            subtitle,
            sec_cards,
            new_rec_tag,
            new_rec_desc,
            best_tag,
            best_desc,
            sale_tag,
            sale_desc,
            manual_tag,
            manual_desc,
            sec_tips,
            tip_sync_title,
            tip_sync_desc,
            tip_manual_title,
            tip_manual_desc,
            tip_plan_title,
            tip_plan_desc,
            tip_fav_title,
            tip_fav_desc,
            tip_click_title,
            tip_click_desc,
            btn_start,
        ) = match lang {
            AppLanguage::PtBr => (
                "BEM-VINDO AO WAITLIST",
                "Guia rápido para aproveitar ao máximo suas promoções da Steam.",
                "CORES E TAGS DOS CARDS",
                "NOVO RECORDE",
                "Destaque dourado: oportunidade imperdível! O desconto atual superou o menor preço histórico ou renovou o recorde nesta promoção.",
                "MELHOR PREÇO",
                "Destaque azul: o jogo igualou o menor preço histórico que já tinha acontecido antes.",
                "EM PROMOÇÃO",
                "Destaque verde: promoção comum na Steam — compare com o RECORDE para saber se vale esperar.",
                "FORA DA WISHLIST",
                "Jogo adicionado manualmente fora da sua lista da Steam. Se você adicioná-lo na Steam depois, ele entra automaticamente na sincronização.",
                "RECURSOS PRINCIPAIS",
                "Sincronizar lista de desejos da Steam",
                "Conecte sua conta pelo login oficial da Steam ou SteamID64 para sincronizar toda a sua wishlist automaticamente em segundo plano.",
                "Adicionar jogos manualmente (+ ADICIONAR JOGO)",
                "Clique em \"+ ADICIONAR JOGO\" na barra superior para pesquisar qualquer jogo direto na loja da Steam e acompanhar o preço dele.",
                "Orçamento e Carrinho de Compras",
                "Use o campo \"Até R$...\" para filtrar o que cabe no seu saldo e clique no carrinho dos cards para somar o total e a economia antes de comprar.",
                "Favoritos (★)",
                "Marque com estrela os jogos que você mais quer para filtrar rapidamente ou receber notificações exclusivas deles.",
                "Clique no card",
                "Abre o painel de detalhes com gráfico de histórico de preços, veredito de compra, lojas oficiais mais baratas e atalho para a Steam.",
                "Entendi, começar",
            ),
            AppLanguage::EsEs => (
                "BIENVENIDO A WAITLIST",
                "Guía rápida para aprovechar al máximo las ofertas de Steam.",
                "COLORES Y ETIQUETAS",
                "NUEVO RÉCORD",
                "Borde dorado: ¡oportunidad imperdible! El descuento actual superó el mínimo histórico o marcó un nuevo récord en esta oferta.",
                "MEJOR PRECIO",
                "Borde azul: el juego igualó su precio mínimo histórico anterior.",
                "EN OFERTA",
                "Borde verde: oferta normal en Steam — compárala con el RÉCORD para decidir si esperar.",
                "FUERA DE WISHLIST",
                "Juego añadido manualmente fuera de tu lista de Steam. Si luego lo añades en Steam, pasará a sincronizarse automáticamente.",
                "FUNCIONES PRINCIPALES",
                "Sincronizar lista de deseados de Steam",
                "Conecta tu cuenta con el inicio oficial de Steam o SteamID64 para sincronizar toda tu lista automáticamente en segundo plano.",
                "Añadir juegos manualmente (+ AÑADIR JUEGO)",
                "Pulsa \"+ AÑADIR JUEGO\" en la barra superior para buscar cualquier juego directo en Steam y seguir su precio.",
                "Presupuesto y Carrito de Compras",
                "Usa el campo \"Hasta...\" para filtrar por tu presupuesto y pulsa el carrito en las tarjetas para calcular el total y el ahorro.",
                "Favoritos (★)",
                "Marca con estrella tus juegos prioritarios para filtrarlos rápido o recibir notificaciones solo de ellos.",
                "Clic en la tarjeta",
                "Abre los detalles del juego con gráfico de precios, veredicto de compra, tiendas oficiales más baratas y acceso a Steam.",
                "Entendido, empezar",
            ),
            AppLanguage::JaJp => (
                "WAITLIST へようこそ",
                "Steamのセールを最大限に活用するためのクイックガイドです。",
                "カードの色とタグ",
                "最安値更新",
                "ゴールド：見逃せないチャンス！過去最安値を更新した新しい記録です。",
                "最安値",
                "ブルー：過去に記録された最安値と同額になっています。",
                "セール中",
                "グリーン：通常のセール中です（最安値記録と比較できます）。",
                "リスト外",
                "Steamウィッシュリスト外から手動で追加されたゲームです。後でSteamに追加すると自動で同期対象になります。",
                "主な機能",
                "Steamウィッシュリスト同期",
                "公式SteamログインまたはSteamID64で接続すると、バックグラウンドで自動同期されます。",
                "手動でゲームを追加 (+ ゲーム追加)",
                "上部の「+ ゲーム追加」からSteamストアを直接検索して価格を追跡できます。",
                "予算フィルター＆購入カート",
                "上限金額で絞り込み、カードのカートボタンで合計金額と割引額をまとめて計算できます。",
                "お気に入り (★)",
                "気になるゲームに星を付けて絞り込みや専用通知を受け取れます。",
                "カードをクリック",
                "価格履歴グラフ、買い時判定、より安い公式ストア比較、Steamへのリンクを含む詳細モーダルを開きます。",
                "はじめる",
            ),
            _ => (
                "WELCOME TO WAITLIST",
                "A quick guide to spotting the best deals across your Steam wishlist.",
                "CARD COLORS & TAGS",
                "NEW RECORD",
                "Gold highlight: unmissable deal! The current discount beat the previous all-time low or set a brand-new record in this sale.",
                "BEST PRICE",
                "Blue highlight: the game matched its previously recorded all-time lowest price.",
                "ON SALE",
                "Green highlight: regular Steam sale — compare with ALL-TIME LOW to decide whether to buy or wait.",
                "NOT ON WISHLIST",
                "Game added manually outside your Steam wishlist. If you later add it on Steam, it automatically merges into your synced list.",
                "KEY FEATURES",
                "Sync Steam Wishlist",
                "Sign in with Steam or paste your SteamID64 to keep your entire wishlist synced automatically in the background.",
                "Add games manually (+ ADD GAME)",
                "Click \"+ ADD GAME\" in the top toolbar to search directly on the Steam Store and track any game.",
                "Budget Filter & Shopping Cart",
                "Type a max budget in the toolbar to see what fits your wallet, and click the cart icon on cards to total your cost and savings.",
                "Favorites (★)",
                "Star your top-priority games to filter them quickly or get notifications exclusively for them.",
                "Click any card",
                "Opens the game details popup with a price history chart, purchase verdict, cheaper official stores, and a Steam shortcut.",
                "Got it, let's start",
            ),
        };

        let tips = [
            (tip_sync_title, tip_sync_desc),
            (tip_manual_title, tip_manual_desc),
            (tip_plan_title, tip_plan_desc),
            (tip_fav_title, tip_fav_desc),
            (tip_click_title, tip_click_desc),
        ];

        deferred(
            div()
                .id("welcome-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_close_welcome_modal))
                .child(
                    div()
                        .id("welcome-modal-dialog")
                        .w(px(540.0))
                        .max_h(relative(0.88))
                        .flex()
                        .flex_col()
                        
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).flex_shrink_0().bg(rgb(STEAM_BLUE)))
                        // Header
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_TOPBAR))
                                .border_b_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .relative()
                                                .w(px(22.0))
                                                .h(px(22.0))
                                                .flex_shrink_0()
                                                .child(
                                                    svg()
                                                        .path("icons/logo_w.svg")
                                                        .absolute()
                                                        .inset_0()
                                                        .size(px(22.0))
                                                        .text_color(rgb(STEAM_TEXT)),
                                                )
                                                .child(
                                                    svg()
                                                        .path("icons/logo_arrow.svg")
                                                        .absolute()
                                                        .inset_0()
                                                        .size(px(22.0))
                                                        .text_color(rgb(STEAM_SALE_LIME)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(1.0))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT))
                                                        .child(title),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(subtitle),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("btn-close-welcome")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_close_welcome_modal))
                                        .child("×"),
                                ),
                        )
                        // Scrollable Body
                        .child(
                            div()
                                .id("welcome-modal-body-scroll")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(16.0))
                                // Section 1: Card Colors & Tags Legend
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_BLUE))
                                                .child(sec_cards),
                                        )
                                        // 1. New Record (Gold)
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(10.0))
                                                
                                                .bg(rgb(0x212420))
                                                .border_1()
                                                .border_l(px(3.0))
                                                .border_color(rgb(STEAM_STAR_GOLD))
                                                .flex()
                                                .flex_col()
                                                .gap(px(5.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .child(
                                                            div()
                                                                .px(px(7.0))
                                                                .py(px(1.0))
                                                                
                                                                .bg(rgb(STEAM_STAR_GOLD))
                                                                .flex()
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(4.0))
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(0x141a21))
                                                                .child(
                                                                    svg()
                                                                        .path("icons/flame.svg")
                                                                        .size(px(11.0))
                                                                        .text_color(rgb(0x141a21)),
                                                                )
                                                                .child(new_rec_tag),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(new_rec_desc),
                                                ),
                                        )
                                        // 2. Best Price (Steam Blue)
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(10.0))
                                                
                                                .bg(rgb(0x13293d))
                                                .border_1()
                                                .border_l(px(3.0))
                                                .border_color(rgb(0x38b0ff))
                                                .flex()
                                                .flex_col()
                                                .gap(px(5.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .child(
                                                            div()
                                                                .px(px(7.0))
                                                                .py(px(1.0))
                                                                
                                                                .bg(rgb(STEAM_BLUE_BTN))
                                                                .flex()
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(3.0))
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child(
                                                                    svg()
                                                                        .path("icons/dollar.svg")
                                                                        .size(px(11.0))
                                                                        .text_color(rgb(STEAM_TEXT)),
                                                                )
                                                                .child(best_tag),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(best_desc),
                                                ),
                                        )
                                        // 3. Regular Sale (Steam Green)
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(10.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_l(px(3.0))
                                                .border_color(rgb(STEAM_SALE_BADGE_BG))
                                                .flex()
                                                .flex_col()
                                                .gap(px(5.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .child(
                                                            div()
                                                                .px(px(7.0))
                                                                .py(px(1.0))
                                                                
                                                                .bg(rgb(STEAM_SALE_BADGE_BG))
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_SALE_LIME))
                                                                .child(sale_tag),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(sale_desc),
                                                ),
                                        )
                                        // 4. Manual / Off Wishlist
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(10.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x233547))
                                                .flex()
                                                .flex_col()
                                                .gap(px(5.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .child(
                                                            div()
                                                                .px(px(7.0))
                                                                .py(px(1.0))
                                                                
                                                                .bg(rgb(0x1f2d3d))
                                                                .border_1()
                                                                .border_color(rgb(0x364f66))
                                                                .text_xs()
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(manual_tag),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(manual_desc),
                                                ),
                                        ),
                                )
                                .child(div().w_full().h(px(1.0)).bg(rgb(0x233547)))
                                // Section 2: Key Features
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_BLUE))
                                                .child(sec_tips),
                                        )
                                        .children(tips.into_iter().map(|(t, d)| {
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(10.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x233547))
                                                .flex()
                                                .flex_col()
                                                .gap(px(3.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT))
                                                        .child(t),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(d),
                                                )
                                        })),
                                ),
                        )
                        // Footer
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_t_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .child(
                                    div()
                                        .id("btn-welcome-start")
                                        .h(px(34.0))
                                        .px(px(20.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_BLUE_BTN))
                                        .hover(|s| s.bg(rgb(STEAM_BLUE_BTN_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .on_click(cx.listener(Self::on_close_welcome_modal))
                                        .child(btn_start),
                                ),
                        )
                        .with_animation(
                            "welcome-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "welcome-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(10)
    }

    /// Update Available Popup Modal (shown automatically on new GitHub Release or manual check).
    /// Dismissing keeps the update saved inside Settings with an "Update now" button.
    fn render_update_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let upd = self.available_update.clone();
        let new_ver = upd
            .as_ref()
            .map(|u| u.version.clone())
            .unwrap_or_default();
        let release_notes = upd.as_ref().and_then(|u| u.notes.clone());

        let (title, body, notes_hdr, later_hint, btn_later, btn_update) = match lang {
            AppLanguage::PtBr => (
                "NOVA ATUALIZAÇÃO DISPONÍVEL",
                format!(
                    "Uma nova versão do Waitlist (v{}) está disponível. Deseja atualizar agora?",
                    new_ver
                ),
                "NOVIDADES DESTA VERSÃO",
                "Se preferir atualizar depois, o botão \"Atualizar agora\" ficará salvo em Configurações.",
                "Depois",
                "Atualizar agora ↗",
            ),
            AppLanguage::EsEs => (
                "NUEVA ACTUALIZACIÓN DISPONIBLE",
                format!(
                    "Hay una nueva versión de Waitlist (v{}) disponible. ¿Quieres actualizar ahora?",
                    new_ver
                ),
                "NOVEDADES",
                "Si prefieres actualizar después, el botón \"Actualizar ahora\" quedará guardado en Ajustes.",
                "Más tarde",
                "Actualizar ahora ↗",
            ),
            AppLanguage::JaJp => (
                "新しいアップデートがあります",
                format!(
                    "Waitlist の最新バージョン（v{}）が利用可能です。今すぐ更新しますか？",
                    new_ver
                ),
                "リリースノート",
                "後で更新する場合も、設定画面からいつでも「今すぐ更新」できます。",
                "あとで",
                "今すぐ更新 ↗",
            ),
            _ => (
                "UPDATE AVAILABLE",
                format!(
                    "A new version of Waitlist (v{}) is available. Would you like to update now?",
                    new_ver
                ),
                "WHAT'S NEW",
                "If you choose later, the \"Update now\" button will stay available in Settings.",
                "Later",
                "Update now ↗",
            ),
        };

        deferred(
            div()
                .id("update-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_dismiss_update_modal))
                .child(
                    div()
                        .id("update-modal-dialog")
                        .w(px(480.0))
                        .max_h(relative(0.85))
                        .flex()
                        .flex_col()
                        
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).flex_shrink_0().bg(rgb(STEAM_SALE_LIME)))
                        // Header
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_TOPBAR))
                                .border_b_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .id("btn-close-update-modal")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_dismiss_update_modal))
                                        .child("×"),
                                ),
                        )
                        // Scrollable Body
                        .child(
                            div()
                                .id("update-modal-body-scroll")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                // Version transition badges
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .px(px(8.0))
                                                .py(px(2.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x2c445c))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(format!("v{}", api::APP_VERSION)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child("→"),
                                        )
                                        .child(
                                            div()
                                                .px(px(8.0))
                                                .py(px(2.0))
                                                
                                                .bg(rgb(STEAM_SALE_BADGE_BG))
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_SALE_LIME))
                                                .child(format!("v{}", new_ver)),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(body),
                                )
                                .when_some(release_notes, |el, notes| {
                                    el.child(
                                        div()
                                            .w_full()
                                            .min_w_0()
                                            .p(px(12.0))
                                            
                                            .bg(rgb(STEAM_SUBHEADER))
                                            .border_1()
                                            .border_color(rgb(0x233547))
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_BLUE))
                                                    .child(notes_hdr),
                                            )
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .text_xs()
                                                    .text_color(rgb(STEAM_TEXT_SEC))
                                                    .child(notes),
                                            ),
                                    )
                                })
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .child(later_hint),
                                ),
                        )
                        // Footer
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_t_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .id("btn-update-later")
                                        .h(px(34.0))
                                        .px(px(16.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_BTN_SEC))
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(STEAM_TEXT_SEC))
                                        .on_click(cx.listener(Self::on_dismiss_update_modal))
                                        .child(btn_later),
                                )
                                .child(
                                    div()
                                        .id("btn-update-now-modal")
                                        .h(px(34.0))
                                        .px(px(18.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_GREEN_BTN))
                                        .hover(|s| s.bg(rgb(STEAM_GREEN_BTN_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(0xe8f9c8))
                                        .on_click(cx.listener(Self::on_install_update_click))
                                        .child(btn_update),
                                ),
                        )
                        .with_animation(
                            "update-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "update-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(11)
    }

    /// Settings Page (dedicated in-app screen, replacing the old modal)
    fn render_settings_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let notif = self.state.notification_mode;
        let notif_enabled = notif != NotificationMode::Off;
        let open_in = self.state.open_links_in;
        let autostart = self.state.launch_at_login;
        let hide_dock = self.state.hide_dock_icon_on_close;
        let auto_updates = self.state.auto_check_updates;
        let is_checking_upd = self.is_checking_updates;
        let avail_upd = self.available_update.clone();
        let upd_feedback = self.update_check_feedback.clone();

        let (
            sec_updates,
            auto_upd_lbl,
            auto_upd_sub,
            btn_check_upd,
            checking_upd_lbl,
            new_ver_lbl,
            btn_update_now,
        ) = match lang {
            AppLanguage::PtBr => (
                "ATUALIZAÇÕES",
                "Buscar atualizações automaticamente",
                "Verifica novas versões do Waitlist ao iniciar o aplicativo.",
                "Buscar atualizações",
                "Verificando...",
                "Nova atualização disponível",
                "Atualizar agora ↗",
            ),
            AppLanguage::EsEs => (
                "ACTUALIZACIONES",
                "Buscar actualizaciones automáticamente",
                "Comprueba nuevas versiones de Waitlist al iniciar la aplicación.",
                "Buscar actualizaciones",
                "Comprobando...",
                "Nueva actualización disponible",
                "Actualizar ahora ↗",
            ),
            AppLanguage::JaJp => (
                "アップデート",
                "アップデートを自動確認",
                "アプリ起動時にWaitlistの最新バージョンを確認します。",
                "アップデートを確認",
                "確認中...",
                "新しいバージョンがあります",
                "今すぐ更新 ↗",
            ),
            _ => (
                "UPDATES",
                "Check for updates automatically",
                "Checks for new Waitlist releases on startup.",
                "Check for updates",
                "Checking...",
                "New update available",
                "Update now ↗",
            ),
        };

        let (hide_dock_lbl, hide_dock_sub, sec_data, clear_lbl, clear_sub, btn_clear_wl) =
            match lang {
                AppLanguage::PtBr => (
                    "Ocultar ícone do Dock ao fechar",
                    "Esconde o ícone do Dock quando a janela é fechada, mantendo o Waitlist ativo na barra de menu.",
                    "DADOS",
                    "Limpar Waitlist",
                    "Remove todos os jogos salvos e desvincula a conta Steam.",
                    "Limpar Waitlist",
                ),
                AppLanguage::EsEs => (
                    "Ocultar icono del Dock al cerrar",
                    "Oculta el icono del Dock al cerrar la ventana, manteniendo Waitlist activo en la barra superior.",
                    "DATOS",
                    "Vaciar Waitlist",
                    "Elimina todos los juegos guardados y desvincula la cuenta Steam.",
                    "Vaciar Waitlist",
                ),
                AppLanguage::JaJp => (
                    "閉じた時にDockアイコンを隠す",
                    "ウィンドウを閉じるとDockから非表示になり、メニューバーで動作を続けます。",
                    "データ",
                    "Waitlistをクリア",
                    "保存されたすべてのゲームを削除し、Steam連携を解除します。",
                    "Waitlistをクリア",
                ),
                _ => (
                    "Hide Dock icon when closed",
                    "Hides the Dock icon when the window is closed while keeping Waitlist active in the Menu Bar.",
                    "DATA",
                    "Clear Waitlist",
                    "Removes all saved games and unlinks your Steam account.",
                    "Clear Waitlist",
                ),
            };
        let has_games = !self.state.games.is_empty();

        let (open_in_lbl, opt_steam_client, opt_browser) = match lang {
            AppLanguage::PtBr => ("ABRIR PÁGINA DOS JOGOS EM:", "Cliente Steam", "Navegador"),
            AppLanguage::EsEs => ("ABRIR PÁGINA DE JUEGOS EN:", "Cliente Steam", "Navegador"),
            AppLanguage::JaJp => ("ゲームページの開き方:", "Steamクライアント", "ブラウザ"),
            _ => ("OPEN GAME PAGES IN:", "Steam Client", "Web Browser"),
        };
        let open_in_options = [
            (OpenLinksIn::SteamClient, opt_steam_client),
            (OpenLinksIn::Browser, opt_browser),
        ];

        let (
            title,
            sec_notif,
            notif_enable_lbl,
            notif_enable_sub,
            notif_when_lbl,
            opt_all,
            opt_fav,
            opt_best,
            opt_50,
            opt_75,
            sec_sys,
            autostart_lbl,
            autostart_sub,
            btn_close,
        ) = match lang {
            AppLanguage::PtBr => (
                "CONFIGURAÇÕES",
                "NOTIFICAÇÕES DE PREÇO",
                "Ativar notificações",
                "Receba alertas quando os jogos entrarem em promoção.",
                "NOTIFICAR QUANDO:",
                "Todas as promoções",
                "Apenas favoritos",
                "Melhor preço",
                "50% ou mais",
                "75% ou mais",
                "SISTEMA",
                "Iniciar Waitlist ao ligar o computador",
                "Abre o aplicativo automaticamente no login do sistema.",
                "Fechar",
            ),
            AppLanguage::EsEs => (
                "AJUSTES",
                "NOTIFICACIONES DE PRECIO",
                "Activar notificaciones",
                "Recibe alertas cuando los juegos entren en oferta.",
                "NOTIFICAR CUANDO:",
                "Todas las ofertas",
                "Solo favoritos",
                "Mejor precio",
                "50% o más",
                "75% o más",
                "SISTEMA",
                "Iniciar Waitlist al encender el equipo",
                "Abre la aplicación automáticamente al iniciar sesión.",
                "Cerrar",
            ),
            AppLanguage::JaJp => (
                "設定",
                "通知設定",
                "通知を有効にする",
                "ゲームがセールになった時に通知を受け取ります。",
                "通知する条件:",
                "すべてのセール",
                "お気に入りのみ",
                "最安値",
                "50%オフ以上",
                "75%オフ以上",
                "システム",
                "PC起動時にWaitlistを自動起動",
                "ログイン時にアプリを自動で開きます。",
                "閉じる",
            ),
            _ => (
                "SETTINGS",
                "PRICE NOTIFICATIONS",
                "Enable notifications",
                "Receive alerts when games in your Waitlist go on sale.",
                "NOTIFY FOR:",
                "All sales",
                "Favorites only",
                "Best price",
                "50% or more",
                "75% or more",
                "SYSTEM",
                "Launch Waitlist at login",
                "Automatically start Waitlist when you turn on your computer.",
                "Close",
            ),
        };

        let notif_options: [(NotificationMode, &str); 5] = [
            (NotificationMode::AllSales, opt_all),
            (NotificationMode::FavoritesOnly, opt_fav),
            (NotificationMode::BestPrice, opt_best),
            (NotificationMode::Discount50, opt_50),
            (NotificationMode::Discount75, opt_75),
        ];

        let (backup_lbl, backup_sub, btn_import_lbl, btn_export_lbl) = match lang {
            AppLanguage::PtBr => (
                "Backup da Waitlist (JSON)",
                "Importe ou exporte sua lista de jogos e histórico salvo.",
                "Importar",
                "Exportar",
            ),
            AppLanguage::EsEs => (
                "Copia de seguridad (JSON)",
                "Importa o exporta tu lista de juegos e historial guardado.",
                "Importar",
                "Exportar",
            ),
            AppLanguage::JaJp => (
                "バックアップ (JSON)",
                "ゲームリストと履歴データをインポートまたはエクスポートします。",
                "インポート",
                "エクスポート",
            ),
            _ => (
                "Waitlist Backup (JSON)",
                "Import or export your saved games and price history.",
                "Import",
                "Export",
            ),
        };

        let btn_back_wl = match lang {
            AppLanguage::PtBr => "← Voltar para Waitlist",
            AppLanguage::EsEs => "← Volver a Waitlist",
            AppLanguage::JaJp => "← Waitlistに戻る",
            _ => "← Back to Waitlist",
        };
        let _ = btn_close;

        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .id("settings-page-container")
                    .w_full()
                    .max_w(px(760.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    // Page Header Bar
                    .child(
                        div()
                            .w_full()
                            .p(px(14.0))
                            .bg(rgb(STEAM_SUBHEADER))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(14.0))
                                    .child(
                                        div()
                                            .id("btn-settings-back")
                                            .h(px(32.0))
                                            .px(px(12.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .bg(rgb(STEAM_BTN_SEC))
                                            .hover(|s| {
                                                s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                    .text_color(rgb(STEAM_TEXT))
                                            })
                                            .cursor_pointer()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(STEAM_TEXT_SEC))
                                            .on_click(cx.listener(Self::on_close_settings_modal))
                                            .child(btn_back_wl),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                svg()
                                                    .path("icons/settings.svg")
                                                    .size(px(16.0))
                                                    .text_color(rgb(STEAM_BLUE)),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_TEXT))
                                                    .child(title),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(format!("Waitlist v{}", api::APP_VERSION)),
                            ),
                    )
                    // Settings Content Card
                    .child(
                        div()
                            .w_full()
                            .p(px(20.0))
                            .bg(rgb(STEAM_CARD_BG))
                            .flex()
                            .flex_col()
                            .gap(px(18.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_BLUE))
                                                .child(sec_notif),
                                        )
                                        // Master Notifications Toggle Switch (uniform with System toggle)
                                        .child(
                                            div()
                                                .id("toggle-notif-master")
                                                .p(px(12.0))
                                                .bg(rgb(0x223346))
                                                .hover(|s| s.bg(rgb(0x2a3f56)))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(12.0))
                                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                    cx.stop_propagation();
                                                    let next = if notif_enabled {
                                                        NotificationMode::Off
                                                    } else {
                                                        NotificationMode::AllSales
                                                    };
                                                    this.set_notification_mode(next, cx);
                                                }))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child(notif_enable_lbl),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(notif_enable_sub),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w(px(38.0))
                                                        .h(px(20.0))
                                                        .p(px(2.0))
                                                        .flex_shrink_0()
                                                        .rounded_full()
                                                        .bg(if notif_enabled {
                                                            rgb(STEAM_BLUE_BTN)
                                                        } else {
                                                            rgb(0x2a3748)
                                                        })
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .when(notif_enabled, |el| el.justify_end())
                                                        .when(!notif_enabled, |el| {
                                                            el.justify_start()
                                                        })
                                                        .child(
                                                            div()
                                                                .w(px(16.0))
                                                                .h(px(16.0))
                                                                .rounded_full()
                                                                .bg(rgb(STEAM_TEXT)),
                                                        ),
                                                ),
                                        )
                                        // Uniform 2-column grid of notification categories
                                        .when(notif_enabled, |col| {
                                            col.child(
                                                div()
                                                    .pt(px(2.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(8.0))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                                            .child(notif_when_lbl),
                                                    )
                                                    .child(
                                                        div()
                                                            .grid()
                                                            .grid_cols(2)
                                                            .gap(px(8.0))
                                                            .children(
                                                                notif_options
                                                                    .into_iter()
                                                                    .enumerate()
                                                                    .map(|(idx, (mode, label))| {
                                                                        let active = notif == mode;
                                                                        div()
                                                                            .id(SharedString::from(
                                                                                format!(
                                                                                    "notif-opt-{}",
                                                                                    idx
                                                                                ),
                                                                            ))
                                                                            .h(px(36.0))
                                                                            .px(px(12.0))
                                                                            .bg(if active {
                                                                                rgb(STEAM_BLUE_BTN)
                                                                            } else {
                                                                                rgb(0x223346)
                                                                            })
                                                                            .hover(|s| {
                                                                                if active {
                                                                                    s.bg(rgb(STEAM_BLUE_BTN_HOVER))
                                                                                } else {
                                                                                    s.bg(rgb(0x2b4159))
                                                                                }
                                                                            })
                                                                            .cursor_pointer()
                                                                            .flex()
                                                                            .flex_row()
                                                                            .items_center()
                                                                            .on_click(cx.listener(
                                                                                move |this,
                                                                                      _ev,
                                                                                      _w,
                                                                                      cx| {
                                                                                    cx.stop_propagation();
                                                                                    this.set_notification_mode(
                                                                                        mode, cx,
                                                                                    );
                                                                                },
                                                                            ))
                                                                            .child(
                                                                                div()
                                                                                    .flex_1()
                                                                                    .min_w_0()
                                                                                    .text_xs()
                                                                                    .font_weight(
                                                                                        if active {
                                                                                            FontWeight::BOLD
                                                                                        } else {
                                                                                            FontWeight::NORMAL
                                                                                        },
                                                                                    )
                                                                                    .text_color(
                                                                                        if active {
                                                                                            rgb(STEAM_TEXT)
                                                                                        } else {
                                                                                            rgb(STEAM_TEXT_SEC)
                                                                                        },
                                                                                    )
                                                                                    .overflow_hidden()
                                                                                    .text_ellipsis()
                                                                                    .whitespace_nowrap()
                                                                                    .child(label),
                                                                            )
                                                                    }),
                                                            ),
                                                    ),
                                            )
                                        }),
                                )
                                .child(div().w_full().h(px(1.0)).bg(rgb(0x233547)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_BLUE))
                                                .child(sec_sys),
                                        )
                                        .child(
                                            div()
                                                .id("toggle-launch-login")
                                                .p(px(12.0))
                                                .bg(rgb(0x223346))
                                                .hover(|s| s.bg(rgb(0x2a3f56)))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(12.0))
                                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_launch_at_login(cx);
                                                }))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child(autostart_lbl),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(autostart_sub),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w(px(38.0))
                                                        .h(px(20.0))
                                                        .p(px(2.0))
                                                        .flex_shrink_0()
                                                        .rounded_full()
                                                        .bg(if autostart {
                                                            rgb(STEAM_BLUE_BTN)
                                                        } else {
                                                            rgb(0x2a3748)
                                                        })
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .when(autostart, |el| el.justify_end())
                                                        .when(!autostart, |el| el.justify_start())
                                                        .child(
                                                            div()
                                                                .w(px(16.0))
                                                                .h(px(16.0))
                                                                .rounded_full()
                                                                .bg(rgb(STEAM_TEXT)),
                                                        ),
                                                ),
                                        )
                                        .when(cfg!(target_os = "macos"), |col| {
                                            col.child(
                                                div()
                                                    .id("toggle-hide-dock")
                                                    .p(px(12.0))
                                                    .bg(rgb(0x223346))
                                                    .hover(|s| s.bg(rgb(0x2a3f56)))
                                                    .cursor_pointer()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap(px(12.0))
                                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                                        cx.stop_propagation();
                                                        this.toggle_hide_dock_icon_on_close(cx);
                                                    }))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .flex()
                                                            .flex_col()
                                                            .gap(px(2.0))
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(rgb(STEAM_TEXT))
                                                                    .child(hide_dock_lbl),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .text_color(rgb(
                                                                        STEAM_TEXT_MUTED,
                                                                    ))
                                                                    .child(hide_dock_sub),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(px(38.0))
                                                            .h(px(20.0))
                                                            .p(px(2.0))
                                                            .flex_shrink_0()
                                                            .rounded_full()
                                                            .bg(if hide_dock {
                                                                rgb(STEAM_BLUE_BTN)
                                                            } else {
                                                                rgb(0x2a3748)
                                                            })
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .when(hide_dock, |el| el.justify_end())
                                                            .when(!hide_dock, |el| {
                                                                el.justify_start()
                                                            })
                                                            .child(
                                                                div()
                                                                    .w(px(16.0))
                                                                    .h(px(16.0))
                                                                    .rounded_full()
                                                                    .bg(rgb(STEAM_TEXT)),
                                                            ),
                                                    ),
                                            )
                                        })
                                        .child(
                                            div()
                                                .pt(px(4.0))
                                                .flex()
                                                .flex_col()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(open_in_lbl),
                                                )
                                                .child(
                                                    div()
                                                        .grid()
                                                        .grid_cols(2)
                                                        .gap(px(8.0))
                                                        .children(
                                                            open_in_options
                                                                .into_iter()
                                                                .enumerate()
                                                                .map(|(idx, (mode, label))| {
                                                                    let active = open_in == mode;
                                                                    div()
                                                                        .id(SharedString::from(
                                                                            format!(
                                                                                "open-in-opt-{}",
                                                                                idx
                                                                            ),
                                                                        ))
                                                                        .h(px(36.0))
                                                                        .px(px(12.0))
                                                                        .bg(if active {
                                                                            rgb(STEAM_BLUE_BTN)
                                                                        } else {
                                                                            rgb(0x223346)
                                                                        })
                                                                        .hover(|s| {
                                                                            if active {
                                                                                s.bg(rgb(STEAM_BLUE_BTN_HOVER))
                                                                            } else {
                                                                                s.bg(rgb(0x2b4159))
                                                                            }
                                                                        })
                                                                        .cursor_pointer()
                                                                        .flex()
                                                                        .flex_row()
                                                                        .items_center()
                                                                        .on_click(cx.listener(
                                                                            move |this,
                                                                                  _ev,
                                                                                  _w,
                                                                                  cx| {
                                                                                cx.stop_propagation();
                                                                                this.set_open_links_in(
                                                                                    mode, cx,
                                                                                );
                                                                            },
                                                                        ))
                                                                        .child(
                                                                            div()
                                                                                .flex_1()
                                                                                .min_w_0()
                                                                                .text_xs()
                                                                                .font_weight(
                                                                                    if active {
                                                                                        FontWeight::BOLD
                                                                                    } else {
                                                                                        FontWeight::NORMAL
                                                                                    },
                                                                                )
                                                                                .text_color(
                                                                                    if active {
                                                                                        rgb(STEAM_TEXT)
                                                                                    } else {
                                                                                        rgb(STEAM_TEXT_SEC)
                                                                                    },
                                                                                )
                                                                                .overflow_hidden()
                                                                                .text_ellipsis()
                                                                                .whitespace_nowrap()
                                                                                .child(label),
                                                                        )
                                                                }),
                                                        ),
                                                ),
                                        ),
                                )
                                .child(div().w_full().h(px(1.0)).bg(rgb(0x233547)))
                                // Updates Section: Current version, auto-check toggle, manual check & saved Update Now
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_BLUE))
                                                        .child(sec_updates),
                                                )
                                                .child(
                                                    div()
                                                        .px(px(7.0))
                                                        .py(px(1.0))
                                                        .bg(rgb(STEAM_SUBHEADER))
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(format!("v{}", api::APP_VERSION)),
                                                ),
                                        )
                                        // Auto check toggle
                                        .child(
                                            div()
                                                .id("toggle-auto-updates")
                                                .p(px(12.0))
                                                .bg(rgb(0x223346))
                                                .hover(|s| s.bg(rgb(0x2a3f56)))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(12.0))
                                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_auto_check_updates(cx);
                                                }))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child(auto_upd_lbl),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(auto_upd_sub),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w(px(38.0))
                                                        .h(px(20.0))
                                                        .p(px(2.0))
                                                        .flex_shrink_0()
                                                        .rounded_full()
                                                        .bg(if auto_updates {
                                                            rgb(STEAM_BLUE_BTN)
                                                        } else {
                                                            rgb(0x2a3748)
                                                        })
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .when(auto_updates, |el| el.justify_end())
                                                        .when(!auto_updates, |el| {
                                                            el.justify_start()
                                                        })
                                                        .child(
                                                            div()
                                                                .w(px(16.0))
                                                                .h(px(16.0))
                                                                .rounded_full()
                                                                .bg(rgb(STEAM_TEXT)),
                                                        ),
                                                ),
                                        )
                                        // Saved Update Available Card (shown whenever a newer release exists!)
                                        .when_some(avail_upd, |col, upd| {
                                            col.child(
                                                div()
                                                    .p(px(12.0))
                                                    
                                                    .bg(rgb(0x162922))
                                                    .border_1()
                                                    .border_l(px(3.0))
                                                    .border_color(rgb(STEAM_SALE_LIME))
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap(px(12.0))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .flex()
                                                            .flex_col()
                                                            .gap(px(2.0))
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(FontWeight::BOLD)
                                                                    .text_color(rgb(
                                                                        STEAM_SALE_LIME,
                                                                    ))
                                                                    .child(new_ver_lbl),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .text_color(rgb(STEAM_TEXT_SEC))
                                                                    .child(format!(
                                                                        "v{} → v{}",
                                                                        api::APP_VERSION,
                                                                        upd.version
                                                                    )),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("btn-update-now-settings")
                                                            .h(px(32.0))
                                                            .px(px(12.0))
                                                            .flex_shrink_0()
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            
                                                            .bg(rgb(STEAM_GREEN_BTN))
                                                            .hover(|s| {
                                                                s.bg(rgb(STEAM_GREEN_BTN_HOVER))
                                                            })
                                                            .cursor_pointer()
                                                            .text_xs()
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(rgb(0xe8f9c8))
                                                            .on_click(cx.listener(
                                                                Self::on_install_update_click,
                                                            ))
                                                            .child(btn_update_now),
                                                    ),
                                            )
                                        })
                                        // Manual Check for Updates button + status feedback
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(10.0))
                                                .child(
                                                    div()
                                                        .id("btn-check-updates")
                                                        .h(px(32.0))
                                                        .px(px(12.0))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .bg(rgb(STEAM_BTN_SEC))
                                                        .hover(|s| {
                                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                                .text_color(rgb(STEAM_TEXT))
                                                        })
                                                        .cursor_pointer()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            this.check_for_updates(true, cx);
                                                        }))
                                                        .child(if is_checking_upd {
                                                            checking_upd_lbl
                                                        } else {
                                                            btn_check_upd
                                                        }),
                                                )
                                                .when_some(upd_feedback, |row, msg| {
                                                    row.child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .text_xs()
                                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                                            .child(msg),
                                                    )
                                                }),
                                        ),
                                )
                                .child(div().w_full().h(px(1.0)).bg(rgb(0x233547)))
                                // Data Section: Import / Export Backup + Clear Waitlist
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_BLUE))
                                                .child(sec_data),
                                        )
                                        // Backup Import / Export row
                                        .child(
                                            div()
                                                .p(px(12.0))
                                                .bg(rgb(0x223346))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(12.0))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child(backup_lbl),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(backup_sub),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(8.0))
                                                        .flex_shrink_0()
                                                        .child(
                                                            div()
                                                                .id("btn-import")
                                                                .h(px(32.0))
                                                                .px(px(12.0))
                                                                .flex()
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(6.0))
                                                                .bg(rgb(STEAM_BTN_SEC))
                                                                .hover(|s| {
                                                                    s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                                        .text_color(rgb(STEAM_TEXT))
                                                                })
                                                                .cursor_pointer()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                                .on_click(
                                                                    cx.listener(Self::on_import_click),
                                                                )
                                                                .child(
                                                                    svg()
                                                                        .path("icons/import.svg")
                                                                        .size(px(14.0))
                                                                        .text_color(rgb(
                                                                            STEAM_TEXT_SEC,
                                                                        )),
                                                                )
                                                                .child(btn_import_lbl),
                                                        )
                                                        .when(has_games, |row| {
                                                            row.child(
                                                                div()
                                                                    .id("btn-export")
                                                                    .h(px(32.0))
                                                                    .px(px(12.0))
                                                                    .flex()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .gap(px(6.0))
                                                                    .bg(rgb(STEAM_BTN_SEC))
                                                                    .hover(|s| {
                                                                        s.bg(rgb(
                                                                            STEAM_BTN_SEC_HOVER,
                                                                        ))
                                                                        .text_color(rgb(STEAM_TEXT))
                                                                    })
                                                                    .cursor_pointer()
                                                                    .text_xs()
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(rgb(STEAM_TEXT_SEC))
                                                                    .on_click(cx.listener(
                                                                        Self::on_export_click,
                                                                    ))
                                                                    .child(
                                                                        svg()
                                                                            .path(
                                                                                "icons/export.svg",
                                                                            )
                                                                            .size(px(14.0))
                                                                            .text_color(rgb(
                                                                                STEAM_TEXT_SEC,
                                                                            )),
                                                                    )
                                                                    .child(btn_export_lbl),
                                                            )
                                                        }),
                                                ),
                                        )
                                        // Clear Waitlist row
                                        .when(has_games, |col| {
                                            col.child(
                                                div()
                                                    .p(px(12.0))
                                                    .bg(rgb(0x223346))
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap(px(12.0))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .flex()
                                                            .flex_col()
                                                            .gap(px(2.0))
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(rgb(STEAM_TEXT))
                                                                    .child(clear_lbl),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .text_color(rgb(
                                                                        STEAM_TEXT_MUTED,
                                                                    ))
                                                                    .child(clear_sub),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("btn-clear-waitlist")
                                                            .h(px(32.0))
                                                            .px(px(12.0))
                                                            .flex_shrink_0()
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .bg(rgb(STEAM_DANGER_BG))
                                                            .hover(|s| {
                                                                s.bg(rgb(STEAM_DANGER_HOVER))
                                                                    .text_color(rgb(STEAM_TEXT))
                                                            })
                                                            .cursor_pointer()
                                                            .text_xs()
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(rgb(0xffc7c7))
                                                            .on_click(cx.listener(
                                                                Self::on_open_clear_modal,
                                                            ))
                                                            .child(btn_clear_wl),
                                                    ),
                                            )
                                        }),
                                ),
                        ),
            )
    }

    /// Steam Account Modal — cleanly separated into 3 states with scrollable body:
    /// 1. Linking loading screen (`is_linking_steam`)
    /// 2. Linked account overview + inline unlink confirmation (`has_linked`)
    /// 3. Unlinked sign-in via Steam OpenID 2.0 or manual SteamID64 (`!has_linked`)
    fn render_steam_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let is_focused = self.steam_input.focus.is_focused(window);
        let is_empty = self.steam_input.value.is_empty();
        let has_linked = !self.state.steam_id.is_empty();
        let synced_count = self
            .state
            .games
            .iter()
            .filter(|g| g.source == GameSource::SteamWishlist)
            .count();

        let modal_title = if self.confirm_unlink_steam {
            match lang {
                AppLanguage::PtBr => "DESVINCULAR CONTA STEAM",
                AppLanguage::EsEs => "DESVINCULAR CUENTA STEAM",
                AppLanguage::JaJp => "STEAMアカウント連携解除",
                _ => "UNLINK STEAM ACCOUNT",
            }
        } else if has_linked && !self.is_linking_steam {
            match lang {
                AppLanguage::PtBr => "CONTA STEAM",
                AppLanguage::EsEs => "CUENTA STEAM",
                AppLanguage::JaJp => "STEAMアカウント",
                _ => "STEAM ACCOUNT",
            }
        } else {
            match lang {
                AppLanguage::PtBr => "SINCRONIZAR CONTA STEAM",
                AppLanguage::EsEs => "SINCRONIZAR CUENTA STEAM",
                AppLanguage::JaJp => "STEAMアカウント同期",
                _ => "SYNC STEAM ACCOUNT",
            }
        };

        let (btn_close, btn_cancel, btn_back, btn_confirm, btn_unlink, btn_confirm_unlink) =
            match lang {
                AppLanguage::PtBr => (
                    "Fechar",
                    "Cancelar",
                    "Voltar",
                    "Sincronizar",
                    "Desvincular conta",
                    "Confirmar desvinculação",
                ),
                AppLanguage::EsEs => (
                    "Cerrar",
                    "Cancelar",
                    "Volver",
                    "Sincronizar",
                    "Desvincular cuenta",
                    "Confirmar desvinculación",
                ),
                AppLanguage::JaJp => (
                    "閉じる",
                    "キャンセル",
                    "戻る",
                    "同期する",
                    "連携を解除",
                    "解除を確定",
                ),
                _ => (
                    "Close",
                    "Cancel",
                    "Back",
                    "Sync Account",
                    "Unlink account",
                    "Confirm Unlink",
                ),
            };

        let accent_bar_color = if self.confirm_unlink_steam {
            rgb(STEAM_DANGER_BORDER)
        } else {
            rgb(STEAM_BLUE)
        };

        deferred(
            div()
                .id("steam-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_close_steam_modal))
                .child(
                    div()
                        .id("steam-modal-dialog")
                        .w(px(500.0))
                        .max_h(relative(0.88))
                        .flex()
                        .flex_col()
                        
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).flex_shrink_0().bg(accent_bar_color))
                        // Header (clean — no redundant status badge)
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_TOPBAR))
                                .border_b_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(modal_title),
                                )
                                .child(
                                    div()
                                        .id("btn-close-steam-modal")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_close_steam_modal))
                                        .child("×"),
                                ),
                        )
                        // Scrollable Body
                        .child(
                            div()
                                .id("steam-modal-body-scroll")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(if self.is_linking_steam {
                                    // --- STATE 1: Linking Loading Screen ---
                                    let (linking_title, linking_sub) = match lang {
                                        AppLanguage::PtBr => (
                                            "Conectando à sua conta Steam...",
                                            "Carregando perfil, avatar e lista de desejos.",
                                        ),
                                        AppLanguage::EsEs => (
                                            "Conectando a tu cuenta de Steam...",
                                            "Cargando perfil, avatar y lista de deseados.",
                                        ),
                                        AppLanguage::JaJp => (
                                            "Steamアカウントに接続中...",
                                            "プロフィール、アバター、ウィッシュリストを取得しています。",
                                        ),
                                        _ => (
                                            "Connecting to your Steam account...",
                                            "Loading profile, avatar, and wishlist.",
                                        ),
                                    };

                                    div()
                                        .px(px(24.0))
                                        .py(px(40.0))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(14.0))
                                        .child(
                                            div()
                                                .relative()
                                                .w(px(58.0))
                                                .h(px(58.0))
                                                
                                                .overflow_hidden()
                                                .border_1()
                                                .border_color(rgb(STEAM_BLUE))
                                                .child(shimmer_block(
                                                    "modal-link-avatar-skel",
                                                    px(58.0).into(),
                                                    px(58.0),
                                                    false,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap(px(5.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(8.0))
                                                        .child(
                                                            div()
                                                                .w(px(8.0))
                                                                .h(px(8.0))
                                                                .rounded_full()
                                                                .bg(rgb(STEAM_BLUE))
                                                                .with_animation(
                                                                    "steam-linking-dot",
                                                                    Animation::new(
                                                                        Duration::from_millis(900),
                                                                    )
                                                                    .repeat(),
                                                                    |dot, delta| {
                                                                        let alpha = if delta < 0.5 {
                                                                            0.35 + delta * 1.3
                                                                        } else {
                                                                            1.0 - (delta - 0.5) * 1.3
                                                                        };
                                                                        dot.opacity(
                                                                            alpha.clamp(0.3, 1.0),
                                                                        )
                                                                    },
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child(linking_title),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(linking_sub),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .w(px(280.0))
                                                .h(px(4.0))
                                                .mt(px(4.0))
                                                .rounded_full()
                                                .bg(rgb(STEAM_INPUT_BG))
                                                .overflow_hidden()
                                                .relative()
                                                .child(
                                                    div()
                                                        .absolute()
                                                        .top_0()
                                                        .bottom_0()
                                                        .w(relative(0.45))
                                                        .rounded_full()
                                                        .bg(rgb(STEAM_BLUE))
                                                        .with_animation(
                                                            "steam-linking-bar",
                                                            Animation::new(Duration::from_millis(
                                                                1200,
                                                            ))
                                                            .repeat(),
                                                            |bar, delta| {
                                                                bar.left(relative(
                                                                    -0.45 + delta * 1.45,
                                                                ))
                                                            },
                                                        ),
                                                ),
                                        )
                                        .into_any_element()
                                } else if has_linked && self.confirm_unlink_steam {
                                    // --- STATE 2B: Unlink Account Confirmation ---
                                    let (warn_title, warn_body, warn_note) = match lang {
                                        AppLanguage::PtBr => (
                                            "Tem certeza que deseja desvincular sua conta Steam?",
                                            "A sincronização automática com a sua lista de desejos da Steam será desativada.",
                                            "Sua lista atual de jogos permanecerá inalterada — nenhum jogo será removido, a menos que você clique em \"Limpar\".",
                                        ),
                                        AppLanguage::EsEs => (
                                            "¿Seguro que deseas desvincular tu cuenta de Steam?",
                                            "Se desactivará la sincronización automática con tu lista de deseados de Steam.",
                                            "Tu lista actual de juegos permanecerá intacta — no se eliminará ningún juego a menos que pulses \"Vaciar\".",
                                        ),
                                        AppLanguage::JaJp => (
                                            "Steamアカウントの連携を解除しますか？",
                                            "Steamウィッシュリストとの自動同期が停止されます。",
                                            "現在のゲームリストはそのまま残ります。「クリア」を押さない限りゲームは削除されません。",
                                        ),
                                        _ => (
                                            "Are you sure you want to unlink your Steam account?",
                                            "Automatic syncing with your Steam Wishlist will be turned off.",
                                            "Your current game list will remain unchanged — no games will be removed unless you click \"Clear\".",
                                        ),
                                    };

                                    div()
                                        .p(px(20.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(12.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_TEXT))
                                                .child(warn_title),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                .child(warn_body),
                                        )
                                        .child(
                                            div()
                                                .p(px(12.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x2c445c))
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                .child(warn_note),
                                        )
                                        .into_any_element()
                                } else if has_linked {
                                    // --- STATE 2A: Connected Account Overview (clean, focused) ---
                                    let display_user = self
                                        .state
                                        .steam_persona_name
                                        .as_deref()
                                        .filter(|s| !s.trim().is_empty())
                                        .unwrap_or_else(|| lang.unknown_user_label())
                                        .to_string();
                                    let avatar_path = self
                                        .state
                                        .steam_avatar_path
                                        .clone()
                                        .filter(|p| p.exists());
                                    let sid = self.state.steam_id.clone();

                                    let (synced_lbl, info_title, info_desc) = match lang {
                                        AppLanguage::PtBr => (
                                            format!("{} jogos sincronizados com a Steam", synced_count),
                                            "SINCRONIZAÇÃO AUTOMÁTICA ATIVA",
                                            "A cada atualização, jogos adicionados ou removidos na sua lista de desejos da Steam são sincronizados automaticamente. Jogos adicionados manualmente permanecem independentes.",
                                        ),
                                        AppLanguage::EsEs => (
                                            format!("{} juegos sincronizados con Steam", synced_count),
                                            "SINCRONIZACIÓN AUTOMÁTICA ACTIVA",
                                            "En cada actualización, los juegos añadidos o eliminados en tu lista de deseados de Steam se sincronizan automáticamente. Los juegos añadidos manualmente se mantienen independientes.",
                                        ),
                                        AppLanguage::JaJp => (
                                            format!("Steamと同期中のゲーム: {}件", synced_count),
                                            "自動同期が有効",
                                            "更新ごとにSteamウィッシュリストの追加・削除が自動で同期されます。手動で追加したゲームは独立して保持されます。",
                                        ),
                                        _ => (
                                            format!("{} games synced with Steam", synced_count),
                                            "AUTOMATIC SYNC ACTIVE",
                                            "On every refresh, games added or removed on your Steam Wishlist are synced automatically. Manually added games stay completely separate.",
                                        ),
                                    };

                                    div()
                                        .p(px(20.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(14.0))
                                        .child(
                                            div()
                                                .p(px(14.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x2c445c))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(14.0))
                                                .child(
                                                    div()
                                                        .relative()
                                                        .w(px(48.0))
                                                        .h(px(48.0))
                                                        .flex_shrink_0()
                                                        .child(if let Some(path) = avatar_path {
                                                            div()
                                                                .w(px(48.0))
                                                                .h(px(48.0))
                                                                
                                                                .overflow_hidden()
                                                                .border_1()
                                                                .border_color(rgb(0x57cbde))
                                                                .child(
                                                                    img(path)
                                                                        .w_full()
                                                                        .h_full()
                                                                        .object_fit(
                                                                            ObjectFit::Cover,
                                                                        ),
                                                                )
                                                                .into_any_element()
                                                        } else {
                                                            div()
                                                                .w(px(48.0))
                                                                .h(px(48.0))
                                                                
                                                                .bg(rgb(0x2a475e))
                                                                .border_1()
                                                                .border_color(rgb(0x57cbde))
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .text_lg()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .child("U")
                                                                .into_any_element()
                                                        })
                                                        .child(
                                                            div()
                                                                .absolute()
                                                                .right(px(-2.0))
                                                                .bottom(px(-2.0))
                                                                .w(px(10.0))
                                                                .h(px(10.0))
                                                                .rounded_full()
                                                                .bg(rgb(STEAM_SALE_LIME))
                                                                .border_1()
                                                                .border_color(rgb(STEAM_SUBHEADER)),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(3.0))
                                                        .child(
                                                            div()
                                                                .text_base()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_TEXT))
                                                                .overflow_hidden()
                                                                .text_ellipsis()
                                                                .whitespace_nowrap()
                                                                .child(display_user),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(format!("SteamID64: {}", sid)),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_BLUE))
                                                                .child(synced_lbl),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .p(px(14.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x233547))
                                                .flex()
                                                .flex_col()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(info_title),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(info_desc),
                                                ),
                                        )
                                        .into_any_element()
                                } else {
                                    // --- STATE 3: Unlinked — Sign in with Steam or Manual SteamID64 ---
                                    let (
                                        btn_steam_login,
                                        openid_hint,
                                        waiting_lbl,
                                        cancel_wait_lbl,
                                        or_manual,
                                        field_label,
                                        placeholder,
                                        btn_paste,
                                        tut_title,
                                        step1,
                                        step2,
                                        step3,
                                        open_acc_lbl,
                                    ) = match lang {
                                        AppLanguage::PtBr => (
                                            "Entrar com a Steam ↗",
                                            "Abre o login oficial da Steam no navegador — sem precisar copiar ID.",
                                            "Aguardando confirmação no navegador...",
                                            "Cancelar",
                                            "OU USE SEU STEAMID64",
                                            "STEAMID64 (17 DÍGITOS)",
                                            "Ex: 76561198000000000",
                                            "Colar",
                                            "COMO ENCONTRAR SEU STEAMID64",
                                            "Abra a Steam, clique no seu nome no canto superior direito e acesse \"Detalhes da conta\".",
                                            "Logo abaixo do seu nome de usuário, copie o número de 17 dígitos em \"ID Steam\".",
                                            "Certifique-se de que \"Detalhes de jogos\" esteja como Público em Editar perfil → Privacidade.",
                                            "Abrir Detalhes da conta na Steam ↗",
                                        ),
                                        AppLanguage::EsEs => (
                                            "Iniciar sesión con Steam ↗",
                                            "Abre el inicio oficial de Steam en el navegador, sin copiar tu ID.",
                                            "Esperando confirmación en el navegador...",
                                            "Cancelar",
                                            "O USA TU STEAMID64",
                                            "STEAMID64 (17 DÍGITOS)",
                                            "Ej: 76561198000000000",
                                            "Pegar",
                                            "CÓMO ENCONTRAR TU STEAMID64",
                                            "Abre Steam, haz clic en tu nombre arriba a la derecha y entra en \"Detalles de la cuenta\".",
                                            "Debajo de tu nombre de usuario, copia el número de 17 dígitos en \"ID de Steam\".",
                                            "Asegúrate de que \"Detalles de juegos\" esté en Público en Editar perfil → Privacidad.",
                                            "Abrir Detalles de la cuenta en Steam ↗",
                                        ),
                                        AppLanguage::JaJp => (
                                            "Steamでサインイン ↗",
                                            "ブラウザで公式Steamログインを開きます（ID入力不要）。",
                                            "ブラウザでの認証を待機中...",
                                            "キャンセル",
                                            "またはSTEAMID64を入力",
                                            "STEAMID64（17桁）",
                                            "例: 76561198000000000",
                                            "貼り付け",
                                            "STEAMID64の確認方法",
                                            "Steamを開き、右上のユーザー名をクリックして「アカウント詳細」を開きます。",
                                            "ユーザー名の下に表示される17桁の「Steam ID」をコピーしてください。",
                                            "プロフィール編集 → プライバシー設定で「ゲームの詳細」が「公開」になっていることを確認してください。",
                                            "Steamアカウント詳細を開く ↗",
                                        ),
                                        _ => (
                                            "Sign in with Steam ↗",
                                            "Opens official Steam sign-in in your browser — no need to copy your ID.",
                                            "Waiting for confirmation in browser...",
                                            "Cancel",
                                            "OR USE YOUR STEAMID64",
                                            "STEAMID64 (17 DIGITS)",
                                            "e.g. 76561198000000000",
                                            "Paste",
                                            "HOW TO FIND YOUR STEAMID64",
                                            "Open Steam, click your username in the top-right corner, and go to \"Account details\".",
                                            "Right under your username, copy the 17-digit number labeled \"Steam ID\".",
                                            "Make sure \"Game details\" is set to Public under Edit Profile → Privacy Settings.",
                                            "Open Steam Account Details ↗",
                                        ),
                                    };

                                    let steps = [("1", step1), ("2", step2), ("3", step3)];

                                    div()
                                        .p(px(20.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(14.0))
                                        .when_some(self.error_message.clone(), |el, err| {
                                            el.child(
                                                div()
                                                    .px(px(12.0))
                                                    .py(px(8.0))
                                                    
                                                    .bg(rgb(STEAM_DANGER_BG))
                                                    .border_1()
                                                    .border_color(rgb(STEAM_DANGER_BORDER))
                                                    .text_xs()
                                                    .text_color(rgb(0xffd0d0))
                                                    .child(err),
                                            )
                                        })
                                        // Steam OpenID 2.0 Sign-In
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(8.0))
                                                .child(if self.is_steam_login_waiting {
                                                    div()
                                                        .w_full()
                                                        .h(px(40.0))
                                                        .px(px(14.0))
                                                        
                                                        .bg(rgb(0x1f3447))
                                                        .border_1()
                                                        .border_color(rgb(STEAM_BLUE))
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap(px(10.0))
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(8.0))
                                                                .child(
                                                                    div()
                                                                        .w(px(8.0))
                                                                        .h(px(8.0))
                                                                        .rounded_full()
                                                                        .bg(rgb(STEAM_SALE_LIME))
                                                                        .with_animation(
                                                                            "steam-login-pulse",
                                                                            Animation::new(
                                                                                Duration::from_millis(
                                                                                    900,
                                                                                ),
                                                                            )
                                                                            .repeat(),
                                                                            |dot, delta| {
                                                                                let alpha = if delta
                                                                                    < 0.5
                                                                                {
                                                                                    0.35 + delta
                                                                                        * 1.3
                                                                                } else {
                                                                                    1.0 - (delta
                                                                                        - 0.5)
                                                                                        * 1.3
                                                                                };
                                                                                dot.opacity(
                                                                                    alpha.clamp(
                                                                                        0.3, 1.0,
                                                                                    ),
                                                                                )
                                                                            },
                                                                        ),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        )
                                                                        .text_color(rgb(STEAM_TEXT))
                                                                        .child(waiting_lbl),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .id("btn-cancel-steam-openid")
                                                                .px(px(9.0))
                                                                .py(px(4.0))
                                                                
                                                                .bg(rgb(STEAM_BTN_SEC))
                                                                .hover(|s| {
                                                                    s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                                        .text_color(rgb(STEAM_TEXT))
                                                                })
                                                                .cursor_pointer()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                                .on_click(cx.listener(
                                                                    |this, _ev, _w, cx| {
                                                                        cx.stop_propagation();
                                                                        this.cancel_steam_openid_login();
                                                                        cx.notify();
                                                                    },
                                                                ))
                                                                .child(cancel_wait_lbl),
                                                        )
                                                        .into_any_element()
                                                } else {
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(6.0))
                                                        .child(
                                                            div()
                                                                .id("btn-steam-openid-login")
                                                                .w_full()
                                                                .h(px(40.0))
                                                                
                                                                .bg(rgb(STEAM_GREEN_BTN))
                                                                .border_1()
                                                                .border_color(rgb(0x7ca61c))
                                                                .hover(|s| {
                                                                    s.bg(rgb(STEAM_GREEN_BTN_HOVER))
                                                                })
                                                                .cursor_pointer()
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .text_sm()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(0xe8f9c8))
                                                                .on_click(cx.listener(
                                                                    Self::on_steam_openid_login_click,
                                                                ))
                                                                .child(btn_steam_login),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(openid_hint),
                                                        )
                                                        .into_any_element()
                                                })
                                                .child(
                                                    div()
                                                        .pt(px(4.0))
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(10.0))
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .h(px(1.0))
                                                                .bg(rgb(0x26394d)),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(or_manual),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .h(px(1.0))
                                                                .bg(rgb(0x26394d)),
                                                        ),
                                                ),
                                        )
                                        // Manual SteamID64 input
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_BLUE))
                                                        .child(field_label),
                                                )
                                                .child(
                                                    div()
                                                        .id("steam-id-modal-input")
                                                        .w_full()
                                                        .h(px(38.0))
                                                        .pl(px(12.0))
                                                        .pr(px(5.0))
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        
                                                        .bg(rgb(STEAM_INPUT_BG))
                                                        .border_1()
                                                        .border_color(if is_focused {
                                                            rgb(STEAM_BLUE)
                                                        } else {
                                                            rgb(STEAM_BORDER)
                                                        })
                                                        .hover(|s| {
                                                            s.border_color(if is_focused {
                                                                rgb(STEAM_BLUE)
                                                            } else {
                                                                rgb(0x4b7496)
                                                            })
                                                        })
                                                        .cursor_text()
                                                        .track_focus(&self.steam_input.focus)
                                                        .on_key_down(
                                                            cx.listener(
                                                                Self::on_steam_input_key_down,
                                                            ),
                                                        )
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(|this, ev, window, cx| {
                                                                cx.stop_propagation();
                                                                window
                                                                    .focus(&this.steam_input.focus);
                                                                this.steam_input
                                                                    .handle_mouse_down(ev);
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .on_mouse_move(cx.listener(
                                                            |this, ev, _w, cx| {
                                                                if this
                                                                    .steam_input
                                                                    .handle_mouse_move(ev)
                                                                {
                                                                    cx.notify();
                                                                }
                                                            },
                                                        ))
                                                        .on_mouse_up(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _ev, _w, _cx| {
                                                                this.steam_input.handle_mouse_up();
                                                            }),
                                                        )
                                                        .on_mouse_up_out(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _ev, _w, _cx| {
                                                                this.steam_input.handle_mouse_up();
                                                            }),
                                                        )
                                                        .child(
                                                            self.steam_input.render_canvas(
                                                                placeholder,
                                                                is_focused,
                                                            ),
                                                        )
                                                        .when(!is_empty, |el| {
                                                            el.child(
                                                                div()
                                                                    .id("btn-clear-steam-id")
                                                                    .w(px(20.0))
                                                                    .h(px(20.0))
                                                                    .flex_shrink_0()
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_center()
                                                                    
                                                                    .hover(|s| {
                                                                        s.bg(rgb(
                                                                            STEAM_BTN_SEC_HOVER,
                                                                        ))
                                                                        .text_color(rgb(STEAM_TEXT))
                                                                    })
                                                                    .cursor_pointer()
                                                                    .text_xs()
                                                                    .text_color(rgb(
                                                                        STEAM_TEXT_MUTED,
                                                                    ))
                                                                    .on_click(cx.listener(
                                                                        |this, _ev, window, cx| {
                                                                            cx.stop_propagation();
                                                                            this.steam_input
                                                                                .clear();
                                                                            window.focus(
                                                                                &this
                                                                                    .steam_input
                                                                                    .focus,
                                                                            );
                                                                            cx.notify();
                                                                        },
                                                                    ))
                                                                    .child("×"),
                                                            )
                                                        })
                                                        .child(
                                                            div()
                                                                .id("btn-paste-inside")
                                                                .h(px(26.0))
                                                                .px(px(10.0))
                                                                .flex_shrink_0()
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                
                                                                .bg(rgb(STEAM_BTN_SEC))
                                                                .hover(|s| {
                                                                    s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                                        .text_color(rgb(STEAM_TEXT))
                                                                })
                                                                .cursor_pointer()
                                                                .text_xs()
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(rgb(STEAM_BLUE))
                                                                .on_click(cx.listener(
                                                                    |this, ev, window, cx| {
                                                                        cx.stop_propagation();
                                                                        this.on_steam_paste_click(
                                                                            ev, window, cx,
                                                                        );
                                                                    },
                                                                ))
                                                                .child(btn_paste),
                                                        ),
                                                ),
                                        )
                                        // Tutorial Card
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(14.0))
                                                
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(rgb(0x233547))
                                                .flex()
                                                .flex_col()
                                                .gap(px(9.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(tut_title),
                                                )
                                                .children(steps.into_iter().map(|(num, text)| {
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_row()
                                                        .items_start()
                                                        .gap(px(10.0))
                                                        .child(
                                                            div()
                                                                .w(px(18.0))
                                                                .h(px(18.0))
                                                                .flex_shrink_0()
                                                                .rounded_full()
                                                                .bg(rgb(0x243b52))
                                                                .border_1()
                                                                .border_color(rgb(STEAM_BORDER))
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_BLUE))
                                                                .child(num),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .w_0()
                                                                .min_w_0()
                                                                .text_xs()
                                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                                .child(text),
                                                        )
                                                }))
                                                .child(
                                                    div().pt(px(2.0)).child(
                                                        div()
                                                            .id("link-steam-account-details")
                                                            .cursor_pointer()
                                                            .text_xs()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(rgb(STEAM_BLUE))
                                                            .hover(|s| {
                                                                s.text_color(rgb(STEAM_TEXT))
                                                            })
                                                            .on_click(|_ev, _w, cx| {
                                                                cx.stop_propagation();
                                                                cx.open_url("https://store.steampowered.com/account/");
                                                            })
                                                            .child(open_acc_lbl),
                                                    ),
                                                ),
                                        )
                                        .into_any_element()
                                }),
                        )
                        // Footer
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_t_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(if has_linked && !self.is_linking_steam && !self.confirm_unlink_steam {
                                    div()
                                        .id("btn-unlink-steam")
                                        .h(px(34.0))
                                        .px(px(12.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_DANGER_BG))
                                        .hover(|s| s.bg(rgb(STEAM_DANGER_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xffb4b4))
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.confirm_unlink_steam = true;
                                            cx.notify();
                                        }))
                                        .child(btn_unlink)
                                        .into_any_element()
                                } else {
                                    div().into_any_element()
                                })
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(if self.confirm_unlink_steam {
                                            div()
                                                .id("btn-unlink-back")
                                                .h(px(34.0))
                                                .px(px(16.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                
                                                .bg(rgb(STEAM_BTN_SEC))
                                                .hover(|s| {
                                                    s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                        .text_color(rgb(STEAM_TEXT))
                                                })
                                                .cursor_pointer()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                                    this.confirm_unlink_steam = false;
                                                    cx.notify();
                                                }))
                                                .child(btn_back)
                                                .into_any_element()
                                        } else {
                                            div()
                                                .id("btn-steam-modal-cancel")
                                                .h(px(34.0))
                                                .px(px(16.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                
                                                .bg(if has_linked && !self.is_linking_steam {
                                                    rgb(STEAM_BLUE_BTN)
                                                } else {
                                                    rgb(STEAM_BTN_SEC)
                                                })
                                                .hover(|s| {
                                                    if has_linked && !self.is_linking_steam {
                                                        s.bg(rgb(STEAM_BLUE_BTN_HOVER))
                                                    } else {
                                                        s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                            .text_color(rgb(STEAM_TEXT))
                                                    }
                                                })
                                                .cursor_pointer()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(if has_linked && !self.is_linking_steam {
                                                    rgb(STEAM_TEXT)
                                                } else {
                                                    rgb(STEAM_TEXT_SEC)
                                                })
                                                .on_click(cx.listener(Self::on_close_steam_modal))
                                                .child(if has_linked && !self.is_linking_steam {
                                                    btn_close
                                                } else {
                                                    btn_cancel
                                                })
                                                .into_any_element()
                                        })
                                        .when(self.confirm_unlink_steam, |el| {
                                            el.child(
                                                div()
                                                    .id("btn-confirm-unlink-steam")
                                                    .h(px(34.0))
                                                    .px(px(16.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    
                                                    .bg(rgb(0xa82832))
                                                    .hover(|s| s.bg(rgb(0xc9323e)))
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_TEXT))
                                                    .on_click(
                                                        cx.listener(Self::on_unlink_steam_account),
                                                    )
                                                    .child(btn_confirm_unlink),
                                            )
                                        })
                                        .when(!has_linked && !self.is_linking_steam, |el| {
                                            el.child(
                                                div()
                                                    .id("btn-steam-modal-confirm")
                                                    .h(px(34.0))
                                                    .px(px(18.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    
                                                    .bg(rgb(STEAM_BLUE_BTN))
                                                    .hover(|s| s.bg(rgb(STEAM_BLUE_BTN_HOVER)))
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_TEXT))
                                                    .on_click(cx.listener(
                                                        |this, _ev, _w, cx| {
                                                            this.start_steam_account_sync(cx);
                                                        },
                                                    ))
                                                    .child(btn_confirm),
                                            )
                                        }),
                                ),
                        )
                        .with_animation(
                            "steam-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "steam-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(10)
    }

    /// Confirmation modal when removing a game that belongs to a synced Steam wishlist.
    fn render_remove_synced_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let game_name = self
            .pending_remove_game
            .as_ref()
            .map(|(_, name)| name.clone())
            .unwrap_or_default();

        let (title, body, sub, btn_cancel, btn_confirm) = match lang {
            AppLanguage::PtBr => (
                "REMOVER JOGO DA WISHLIST SINCRONIZADA",
                format!(
                    "\"{}\" faz parte da sua wishlist sincronizada da Steam.",
                    game_name
                ),
                "Se confirmar, o jogo será removido e a sincronização automática com o seu perfil da Steam será desvinculada (seus demais jogos serão mantidos).",
                "Cancelar",
                "Desvincular e remover",
            ),
            AppLanguage::EsEs => (
                "ELIMINAR JUEGO SINCRONIZADO",
                format!(
                    "\"{}\" forma parte de tu lista de deseados sincronizada de Steam.",
                    game_name
                ),
                "Si confirmas, el juego será eliminado y se desvinculará la sincronización automática con tu cuenta Steam (tus demás juegos se mantendrán).",
                "Cancelar",
                "Desvincular y eliminar",
            ),
            AppLanguage::JaJp => (
                "同期済みゲームの削除",
                format!("「{}」は同期中のSteamウィッシュリストに含まれています。", game_name),
                "削除を確定すると、このゲームが削除され、Steamアカウントとの自動同期が解除されます（他のゲームは保持されます）。",
                "キャンセル",
                "連携解除して削除",
            ),
            _ => (
                "REMOVE SYNCED WISHLIST GAME",
                format!(
                    "\"{}\" is part of your synced Steam wishlist.",
                    game_name
                ),
                "Confirming will remove this game and unlink automatic sync with your Steam profile (your other games will be kept).",
                "Cancel",
                "Unlink & Remove",
            ),
        };

        deferred(
            div()
                .id("remove-synced-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_cancel_remove_synced))
                .child(
                    div()
                        .id("remove-synced-dialog")
                        .w(px(470.0))
                        .max_h(relative(0.88))
                        .flex()
                        .flex_col()
                        
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).bg(rgb(STEAM_DANGER_BORDER)))
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .bg(rgb(STEAM_TOPBAR))
                                .border_b_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .id("btn-close-rm-synced")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_cancel_remove_synced))
                                        .child("×"),
                                ),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(body),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(rgb(STEAM_TEXT_SEC))
                                        .child(sub),
                                ),
                        )
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_t_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .id("btn-rm-synced-cancel")
                                        .h(px(34.0))
                                        .px(px(16.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_BTN_SEC))
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(STEAM_TEXT_SEC))
                                        .on_click(cx.listener(Self::on_cancel_remove_synced))
                                        .child(btn_cancel),
                                )
                                .child(
                                    div()
                                        .id("btn-rm-synced-confirm")
                                        .h(px(34.0))
                                        .px(px(18.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(0xa82832))
                                        .hover(|s| s.bg(rgb(0xc9323e)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .on_click(cx.listener(Self::on_confirm_remove_synced))
                                        .child(btn_confirm),
                                ),
                        )
                        .with_animation(
                            "rm-synced-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "rm-synced-bg-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(11)
    }

    fn render_clear_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let count = self.state.games.len();

        let (title, body, sub, btn_cancel, btn_confirm) = match lang {
            AppLanguage::PtBr => (
                "LIMPAR WAITLIST",
                format!("Remover todos os {} jogos da sua Waitlist?", count),
                "Use \"Exportar\" antes se quiser guardar um backup.",
                "Cancelar",
                "Sim, limpar tudo",
            ),
            AppLanguage::EsEs => (
                "VACIAR WAITLIST",
                format!("¿Eliminar todos los {} juegos de tu Waitlist?", count),
                "Usa \"Exportar\" antes si deseas guardar una copia.",
                "Cancelar",
                "Sí, vaciar todo",
            ),
            AppLanguage::JaJp => (
                "リストをクリア",
                format!("{}件のゲームをすべて削除しますか？", count),
                "必要であれば先にエクスポートしてください。",
                "キャンセル",
                "すべて削除",
            ),
            _ => (
                "CLEAR WAITLIST",
                format!("Remove all {} games from your Waitlist?", count),
                "Use \"Export\" first if you want to keep a backup.",
                "Cancel",
                "Yes, clear all",
            ),
        };

        deferred(
            div()
                .id("clear-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_cancel_clear_modal))
                .child(
                    div()
                        .id("clear-modal-dialog")
                        .w(px(440.0))
                        .max_h(relative(0.88))
                        .flex()
                        .flex_col()
                        
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).bg(rgb(STEAM_BLUE)))
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .bg(rgb(STEAM_TOPBAR))
                                .border_b_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .id("btn-close-modal-x")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_cancel_clear_modal))
                                        .child("×"),
                                ),
                        )
                        .child(
                            div()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(div().text_sm().text_color(rgb(STEAM_TEXT_SEC)).child(body))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .child(sub),
                                ),
                        )
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(14.0))
                                .bg(rgb(STEAM_SUBHEADER))
                                .border_t_1()
                                .border_color(rgb(0x232f3e))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .id("btn-modal-cancel")
                                        .h(px(34.0))
                                        .px(px(16.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(STEAM_BTN_SEC))
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(STEAM_TEXT_SEC))
                                        .on_click(cx.listener(Self::on_cancel_clear_modal))
                                        .child(btn_cancel),
                                )
                                .child(
                                    div()
                                        .id("btn-modal-confirm-clear")
                                        .h(px(34.0))
                                        .px(px(18.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        
                                        .bg(rgb(0xa82832))
                                        .hover(|s| s.bg(rgb(0xc9323e)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .on_click(cx.listener(Self::on_confirm_clear_waitlist))
                                        .child(btn_confirm),
                                ),
                        )
                        .with_animation(
                            "clear-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "clear-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(10)
    }

    fn render_skeleton_card(&self, key_id: u64) -> impl IntoElement {
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(14.0))
            .p(px(12.0))
            
            .bg(rgb(STEAM_CARD_BG))
            .border_1()
            .border_color(rgb(0x233345))
            .child(shimmer_block(
                SharedString::from(format!("skel-cover-{}", key_id)),
                px(176.0).into(),
                px(82.0),
                true,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(82.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(shimmer_block(
                                SharedString::from(format!("skel-title-{}", key_id)),
                                relative(0.78).into(),
                                px(16.0),
                                true,
                            ))
                            .child(shimmer_block(
                                SharedString::from(format!("skel-sub-{}", key_id)),
                                relative(0.40).into(),
                                px(11.0),
                                true,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .justify_between()
                            .gap(px(10.0))
                            .child(shimmer_block(
                                SharedString::from(format!("skel-hist-{}", key_id)),
                                px(120.0).into(),
                                px(14.0),
                                true,
                            ))
                            .child(shimmer_block(
                                SharedString::from(format!("skel-price-{}", key_id)),
                                px(112.0).into(),
                                px(28.0),
                                true,
                            )),
                    ),
            )
    }

    fn render_game_card(&self, game: &WishlistGame, cx: &mut Context<Self>) -> impl IntoElement {
        if game.name.is_none() && matches!(game.status, LoadStatus::Pending | LoadStatus::Loading) {
            return self.render_skeleton_card(game.appid).into_any_element();
        }

        let lang = self.lang();
        let currency = self.currency();
        let appid = game.appid;
        let on_sale = game.price.is_on_sale();
        let usd_rate = self.state.usd_to_brl;
        let is_new_record = game.price.is_new_historical_record(usd_rate);
        let is_best_ever = game.price.is_at_historical_low(usd_rate);
        let is_fav = game.is_favorite;
        let is_off_wishlist =
            !self.state.steam_id.is_empty() && game.source == GameSource::Manual;

        let card_bg_hex: u32 = if is_new_record {
            0x212420
        } else if is_best_ever {
            0x13293d
        } else {
            STEAM_CARD_BG
        };
        let card_bg = rgb(card_bg_hex);
        let card_hover_bg = if is_new_record {
            rgb(0x2a2d24)
        } else if is_best_ever {
            rgb(0x18344d)
        } else {
            rgb(STEAM_CARD_HOVER)
        };
        let border_color = if is_new_record {
            rgb(STEAM_STAR_GOLD)
        } else if is_best_ever {
            rgb(0x38b0ff)
        } else if on_sale {
            rgb(STEAM_SALE_BADGE_BG)
        } else {
            rgb(0x233547)
        };

        let failed_label: Option<String> = match &game.status {
            LoadStatus::Failed(msg) => Some(format!("Erro: {}", msg)),
            _ => None,
        };

        let cover_el = if let Some(ref path) = game.cover_path {
            div()
                .w(px(176.0))
                .h(px(82.0))
                .flex_shrink_0()
                
                .overflow_hidden()
                .bg(rgb(STEAM_INPUT_BG))
                .child(
                    img(path.clone())
                        .w(px(176.0))
                        .h(px(82.0))
                        .object_fit(ObjectFit::Cover),
                )
                .into_any_element()
        } else if self.is_syncing || matches!(game.status, LoadStatus::Pending | LoadStatus::Loading)
        {
            shimmer_block(
                SharedString::from(format!("skel-cover-only-{}", appid)),
                px(176.0).into(),
                px(82.0),
                true,
            )
            .into_any_element()
        } else {
            div()
                .w(px(176.0))
                .h(px(82.0))
                .flex_shrink_0()
                
                .bg(rgb(STEAM_INPUT_BG))
                .border_1()
                .border_color(rgb(STEAM_BORDER))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(STEAM_TEXT_MUTED))
                .child("—")
                .into_any_element()
        };

        let historical_low = game
            .price
            .display_historical_low(currency, usd_rate)
            .map(|s| s.to_uppercase());

        let (
            record_lbl,
            new_record_ribbon_lbl,
            best_ribbon_lbl,
            off_wishlist_lbl,
        ) = match lang {
            AppLanguage::PtBr => (
                "RECORDE",
                "NOVO RECORDE",
                "MELHOR PREÇO",
                "FORA DA WISHLIST",
            ),
            AppLanguage::EsEs => (
                "RÉCORD",
                "NUEVO RÉCORD",
                "MEJOR PRECIO",
                "FUERA DE WISHLIST",
            ),
            AppLanguage::JaJp => (
                "最安値記録",
                "最安値更新",
                "最安値",
                "リスト外",
            ),
            _ => (
                "ALL-TIME LOW",
                "NEW RECORD",
                "BEST PRICE",
                "NOT ON WISHLIST",
            ),
        };
        let is_planned = self.planned_appids.contains(&appid);
        let cheaper_ext = game
            .price
            .cheaper_external_deal(usd_rate)
            .map(|(s, c, d)| (s.to_string(), currency.format_cents(c), d.to_string()));
        let has_primary_tag = is_best_ever;

        let steam_price_widget = Self::render_steam_price_box(game, lang, currency, usd_rate);

        div()
            .id(SharedString::from(format!("game-card-{}", appid)))
            .relative()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(14.0))
            .p(px(12.0))
            .bg(card_bg)
            .when(is_best_ever || on_sale, |el| {
                el.border_l(px(3.0)).border_color(border_color)
            })
            .hover(move |s| s.bg(card_hover_bg))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _ev, _w, cx| {
                this.open_detail_modal(appid, cx);
            }))
            .child(cover_el)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(82.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    // Top row: Game Title + Favorite ★ button + Remove × button
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(6.0))
                                    .child(
                                        div().flex_1().min_w_0().child(marquee_text(
                                            game.display_name(),
                                            px(14.0),
                                            px(20.0),
                                            FontWeight::BOLD,
                                            STEAM_TEXT,
                                            card_bg_hex,
                                        )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(4.0))
                                            .flex_shrink_0()
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "plan-game-{}",
                                                        appid
                                                    )))
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .bg(if is_planned {
                                                        rgba(0xbeee1126)
                                                    } else {
                                                        rgba(0xffffff0a)
                                                    })
                                                    .hover(|s| s.bg(rgba(0xbeee1138)))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            this.toggle_planned_game(appid, cx);
                                                        },
                                                    ))
                                                    .child(
                                                        svg()
                                                            .path("icons/cart.svg")
                                                            .size(px(14.0))
                                                            .text_color(if is_planned {
                                                                rgb(STEAM_SALE_LIME)
                                                            } else {
                                                                rgb(STEAM_TEXT_SEC)
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "fav-game-{}",
                                                        appid
                                                    )))
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .bg(if is_fav {
                                                        rgba(0xf5c51824)
                                                    } else {
                                                        rgba(0xffffff0a)
                                                    })
                                                    .text_sm()
                                                    .text_color(if is_fav {
                                                        rgb(STEAM_STAR_GOLD)
                                                    } else {
                                                        rgb(STEAM_TEXT_SEC)
                                                    })
                                                    .hover(|s| {
                                                        s.bg(rgba(0xf5c51836))
                                                            .text_color(rgb(STEAM_STAR_GOLD))
                                                    })
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            this.toggle_favorite(appid, cx);
                                                        },
                                                    ))
                                                    .child(if is_fav { "★" } else { "☆" }),
                                            )
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "rm-game-{}",
                                                        appid
                                                    )))
                                                    .w(px(28.0))
                                                    .h(px(28.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .bg(rgba(0xffffff0a))
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                                    .hover(|s| {
                                                        s.bg(rgb(STEAM_DANGER_BG))
                                                            .text_color(rgb(0xffb4b4))
                                                    })
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            this.remove_single_game(appid, cx);
                                                        },
                                                    ))
                                                    .child("×"),
                                            ),
                                    ),
                            )
                            .when_some(failed_label, |el, msg| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0xf87171))
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .child(msg),
                                )
                            }),
                    )
                    // Bottom row: 2-line ALL-CAPS RECORDE + Steam Price Block
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .justify_between()
                            .gap(px(10.0))
                            .child(
                                div().flex_1().min_w_0().child(if let Some(hist) = historical_low {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(record_lbl),
                                                )
                                                .when_some(
                                                    cheaper_ext.clone(),
                                                    |row, (store, ext_price, deal_id)| {
                                                        row.child(
                                                            div()
                                                                .id(SharedString::from(format!(
                                                                    "card-ext-{}",
                                                                    appid
                                                                )))
                                                                .px(px(5.0))
                                                                .bg(rgba(0x10d99622))
                                                                .hover(|s| {
                                                                    s.bg(rgba(0x10d9963a))
                                                                })
                                                                .cursor_pointer()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TARGET_MINT))
                                                                .on_click(move |_ev, _w, cx| {
                                                                    cx.stop_propagation();
                                                                    cx.open_url(&format!(
                                                                        "https://www.cheapshark.com/redirect?dealID={}",
                                                                        deal_id
                                                                    ));
                                                                })
                                                                .child(format!(
                                                                    "↗ {} ~{}",
                                                                    store, ext_price
                                                                )),
                                                        )
                                                    },
                                                ),
                                        )
                                        .child(marquee_text(
                                            hist,
                                            px(12.0),
                                            px(16.0),
                                            FontWeight::MEDIUM,
                                            if is_new_record {
                                                STEAM_STAR_GOLD
                                            } else if is_best_ever {
                                                STEAM_BLUE
                                            } else {
                                                STEAM_TEXT_SEC
                                            },
                                            card_bg_hex,
                                        ))
                                        .into_any_element()
                                } else if (self.is_syncing
                                    || self.pending_record_appids.contains(&appid))
                                    && !game.price.is_free
                                    && game.price.base_cents.is_some()
                                    && game.price.historical_checked_at.is_none()
                                {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(record_lbl),
                                                )
                                                .when_some(
                                                    cheaper_ext.clone(),
                                                    |row, (store, ext_price, deal_id)| {
                                                        row.child(
                                                            div()
                                                                .id(SharedString::from(format!(
                                                                    "card-ext-{}",
                                                                    appid
                                                                )))
                                                                .px(px(5.0))
                                                                .bg(rgba(0x10d99622))
                                                                .hover(|s| {
                                                                    s.bg(rgba(0x10d9963a))
                                                                })
                                                                .cursor_pointer()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(STEAM_TARGET_MINT))
                                                                .on_click(move |_ev, _w, cx| {
                                                                    cx.stop_propagation();
                                                                    cx.open_url(&format!(
                                                                        "https://www.cheapshark.com/redirect?dealID={}",
                                                                        deal_id
                                                                    ));
                                                                })
                                                                .child(format!(
                                                                    "↗ {} ~{}",
                                                                    store, ext_price
                                                                )),
                                                        )
                                                    },
                                                ),
                                        )
                                        .child(shimmer_block(
                                            SharedString::from(format!("skel-rec-{}", appid)),
                                            px(108.0).into(),
                                            px(12.0),
                                            true,
                                        ))
                                        .into_any_element()
                                } else {
                                    div().into_any_element()
                                }),
                            )
                            .child(steam_price_widget),
                    ),
            )
            // Top-left corner tags painted LAST (on top of cover):
            // - If Best Price only: `★ MELHOR PREÇO` at (-1, -1)
            // - If Off Wishlist only: subtle `FORA DA WISHLIST` at (-1, -1)
            // - If Both: `★ MELHOR PREÇO` first, then `FORA DA WISHLIST` right beside it with spacing
            .when(has_primary_tag || is_off_wishlist, |el| {
                el.child(
                    div()
                        .absolute()
                        .top(px(-1.0))
                        .left(px(-1.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .when(is_best_ever, |row| {
                            row.child(
                                div()
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    
                                    .bg(if is_new_record {
                                        rgb(STEAM_STAR_GOLD)
                                    } else {
                                        rgb(STEAM_BLUE_BTN)
                                    })
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(if is_new_record {
                                        rgb(0x141a21)
                                    } else {
                                        rgb(STEAM_TEXT)
                                    })
                                    .child(if is_new_record {
                                        svg()
                                            .path("icons/flame.svg")
                                            .size(px(11.0))
                                            .text_color(rgb(0x141a21))
                                    } else {
                                        svg()
                                            .path("icons/dollar.svg")
                                            .size(px(11.0))
                                            .text_color(rgb(STEAM_TEXT))
                                    })
                                    .child(if is_new_record {
                                        new_record_ribbon_lbl
                                    } else {
                                        best_ribbon_lbl
                                    }),
                            )
                        })
                        .when(is_off_wishlist, |row| {
                            row.child(
                                div()
                                    .px(px(7.0))
                                    .py(px(2.0))
                                    .when(!has_primary_tag, |tag| tag)
                                    .when(has_primary_tag, |tag| tag)
                                    .bg(rgba(0x16202de6))
                                    .border_r_1()
                                    .border_b_1()
                                    .when(has_primary_tag, |tag| tag.border_l_1())
                                    .border_color(rgb(0x364f66))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(off_wishlist_lbl),
                            )
                        }),
                )
            })
            .with_animation(
                SharedString::from(format!("card-enter-{}", appid)),
                Animation::new(Duration::from_millis(220)),
                |el, delta| el.opacity(0.25 + delta * 0.75),
            )
            .into_any_element()
    }

    /// Interactive SteamDB-style step-line price history chart drawn in GPUI canvas.
    /// Hovering anywhere on the plot shows the exact date, price, and discount for that period.
    fn render_price_history_chart(
        &self,
        game: &WishlistGame,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let currency = self.currency();
        let usd_rate = self.state.usd_to_brl;
        let now_ts = Utc::now().timestamp();

        let base_cents = game
            .price
            .base_cents
            .or(game.price.current_cents)
            .unwrap_or(0);
        let cur_cents = game.price.current_cents.unwrap_or(base_cents);
        let hist_low_cents = game.price.estimated_historical_low_cents(usd_rate);

        if game.price.is_free || base_cents == 0 {
            let empty_lbl = match lang {
                AppLanguage::PtBr => "Jogo gratuito ou sem histórico de preço disponível.",
                AppLanguage::EsEs => "Juego gratuito o sin historial de precios disponible.",
                AppLanguage::JaJp => "無料ゲーム、または価格履歴データがありません。",
                _ => "Free game or no price history available.",
            };
            return div()
                .w_full()
                .h(px(72.0))
                .bg(rgb(STEAM_INPUT_BG))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(STEAM_TEXT_MUTED))
                .child(empty_lbl)
                .into_any_element();
        }

        // Build chronological (timestamp, price_cents, is_record_marker) points
        let mut pts: Vec<(i64, u64, bool)> = Vec::new();
        let start_ts = game
            .price
            .historical_low_date
            .map(|d| d - 90 * 86_400)
            .unwrap_or(now_ts - 180 * 86_400);

        pts.push((start_ts, base_cents, false));

        if let Some(low_c) = hist_low_cents {
            let low_ts = game
                .price
                .historical_low_date
                .filter(|&d| d > start_ts && d < now_ts)
                .unwrap_or(start_ts + (now_ts - start_ts) / 2);
            pts.push((low_ts, low_c, true));
            let after_ts = (low_ts + 14 * 86_400).min(now_ts - 86_400);
            if after_ts > low_ts && cur_cents != low_c {
                pts.push((after_ts, base_cents, false));
            }
        }

        for hp in &game.price.price_history {
            if hp.timestamp >= start_ts && hp.timestamp <= now_ts {
                pts.push((hp.timestamp, hp.price_cents, false));
            }
        }

        pts.push((now_ts, cur_cents, false));
        pts.sort_by_key(|p| p.0);

        let mut min_c = cur_cents.min(base_cents);
        let mut max_c = cur_cents.max(base_cents);
        if let Some(low_c) = hist_low_cents {
            min_c = min_c.min(low_c);
        }
        for &(_, c, _) in &pts {
            min_c = min_c.min(c);
            max_c = max_c.max(c);
        }
        let y_min = ((min_c as f64) * 0.85).floor().max(0.0) as u64;
        let y_max = max_c.max(y_min + 100);
        let y_mid = (y_min + y_max) / 2;

        let min_ts = pts.first().map(|p| p.0).unwrap_or(start_ts);
        let max_ts = pts.last().map(|p| p.0).unwrap_or(now_ts).max(min_ts + 1);

        let fmt_month = |ts: i64| -> String {
            chrono::DateTime::from_timestamp(ts, 0)
                .map(|dt| dt.format("%m/%Y").to_string())
                .unwrap_or_default()
        };
        let fmt_exact = |ts: i64| -> String {
            chrono::DateTime::from_timestamp(ts, 0)
                .map(|dt| match lang {
                    AppLanguage::EnUs => dt.format("%m/%d/%Y").to_string(),
                    AppLanguage::JaJp => dt.format("%Y/%m/%d").to_string(),
                    _ => dt.format("%d/%m/%Y").to_string(),
                })
                .unwrap_or_default()
        };

        let left_date = fmt_month(min_ts);
        let record_date = game.price.historical_low_date.map(fmt_month);
        let right_date = match lang {
            AppLanguage::PtBr => "Hoje",
            AppLanguage::EsEs => "Hoy",
            AppLanguage::JaJp => "今日",
            _ => "Today",
        };
        let (leg_steam, leg_record, leg_now, hover_hint) = match lang {
            AppLanguage::PtBr => (
                "Steam",
                "Recorde",
                "Atual",
                "Passe o mouse no gráfico para ver a data, preço e desconto",
            ),
            AppLanguage::EsEs => (
                "Steam",
                "Récord",
                "Actual",
                "Pasa el cursor sobre el gráfico para ver fecha, precio y descuento",
            ),
            AppLanguage::JaJp => (
                "Steam",
                "最安値",
                "現在",
                "グラフにカーソルを合わせると日付・価格・割引率を表示",
            ),
            _ => (
                "Steam",
                "All-time low",
                "Now",
                "Hover over the chart to inspect exact date, price & discount",
            ),
        };

        // Compute hovered step-line value when cursor is over the chart
        let hover_frac = self.chart_hover_x;
        let hover_info: Option<(i64, u64, u32, bool)> = hover_frac.map(|frac| {
            let hover_ts = min_ts + ((frac.clamp(0.0, 1.0) as f64) * ((max_ts - min_ts) as f64)).round() as i64;
            let mut active_pt = pts[0];
            for &p in &pts {
                if p.0 <= hover_ts {
                    active_pt = p;
                } else {
                    break;
                }
            }
            let disc = if base_cents > 0 && active_pt.1 < base_cents {
                (((base_cents - active_pt.1) as f64 / base_cents as f64) * 100.0).round() as u32
            } else {
                0
            };
            (hover_ts, active_pt.1, disc, active_pt.2)
        });

        let pts_for_canvas = pts;
        let bounds_ref = self.chart_plot_bounds.clone();
        let hover_for_canvas = hover_info.map(|(ts, c, _, _)| (ts, c));

        div()
            .w_full()
            .bg(rgb(STEAM_INPUT_BG))
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            // Interactive hover readout bar
            .child(
                div()
                    .w_full()
                    .h(px(22.0))
                    .px(px(8.0))
                    .bg(rgb(0x16222e))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(if let Some((h_ts, h_cents, h_disc, is_rec)) = hover_info {
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(STEAM_TEXT_SEC))
                                            .child(fmt_exact(h_ts)),
                                    )
                                    .when(is_rec, |row| {
                                        row.child(
                                            div()
                                                .px(px(5.0))
                                                .bg(rgba(0xf5c51824))
                                                .text_size(px(10.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_STAR_GOLD))
                                                .child(leg_record),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .when(h_disc > 0, |row| {
                                        row.child(
                                            div()
                                                .px(px(5.0))
                                                .bg(rgb(STEAM_SALE_BADGE_BG))
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_SALE_LIME))
                                                .child(format!("-{}%", h_disc)),
                                        )
                                    })
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(STEAM_TEXT))
                                            .child(currency.format_cents(h_cents)),
                                    ),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(STEAM_TEXT_MUTED))
                            .child(hover_hint)
                            .into_any_element()
                    }),
            )
            // Chart row: Y-axis labels + Interactive Canvas
            .child(
                div()
                    .w_full()
                    .h(px(136.0))
                    .flex()
                    .flex_row()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(64.0))
                            .h_full()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .justify_between()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(currency.format_cents(y_max)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(currency.format_cents(y_mid)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(currency.format_cents(y_min)),
                            ),
                    )
                    .child(
                        div()
                            .id("price-chart-plot-area")
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .cursor_pointer()
                            .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _w, cx| {
                                let (left, width) = this
                                    .chart_plot_bounds
                                    .lock()
                                    .map(|g| *g)
                                    .unwrap_or((0.0, 0.0));
                                if width > 10.0 {
                                    let mx: f32 = ev.position.x.into();
                                    let frac = ((mx - left) / width).clamp(0.0, 1.0);
                                    this.chart_hover_x = Some(frac);
                                    cx.notify();
                                }
                            }))
                            .on_hover(cx.listener(|this, hovered: &bool, _w, cx| {
                                if !hovered && this.chart_hover_x.is_some() {
                                    this.chart_hover_x = None;
                                    cx.notify();
                                }
                            }))
                            .child(
                                canvas(
                                    move |bounds, _window, _cx| {
                                        if let Ok(mut g) = bounds_ref.lock() {
                                            *g = (bounds.left().into(), bounds.size.width.into());
                                        }
                                    },
                                    move |bounds, _, window, _cx| {
                                        let left: f32 = bounds.left().into();
                                        let top: f32 = bounds.top().into();
                                        let w: f32 = bounds.size.width.into();
                                        let h: f32 = bounds.size.height.into();
                                        if w <= 10.0 || h <= 10.0 {
                                            return;
                                        }
                                        let pad_y = 6.0_f32;
                                        let plot_h = (h - pad_y * 2.0).max(1.0);
                                        let y_span = (y_max - y_min).max(1) as f32;
                                        let t_span = (max_ts - min_ts).max(1) as f32;

                                        let map_x = |ts: i64| -> f32 {
                                            left + (((ts - min_ts) as f32) / t_span)
                                                .clamp(0.0, 1.0)
                                                * w
                                        };
                                        let map_y = |c: u64| -> f32 {
                                            let norm = ((c.saturating_sub(y_min)) as f32 / y_span)
                                                .clamp(0.0, 1.0);
                                            top + pad_y + (1.0 - norm) * plot_h
                                        };

                                        // 3 subtle horizontal gridlines
                                        for frac in [0.0_f32, 0.5, 1.0] {
                                            let gy = top + pad_y + frac * plot_h;
                                            window.paint_quad(fill(
                                                Bounds::from_corners(
                                                    point(px(left), px(gy)),
                                                    point(px(left + w), px(gy + 1.0)),
                                                ),
                                                rgba(0xffffff12),
                                            ));
                                        }

                                        // SteamDB step-line + translucent fill under each step
                                        let bottom_y = top + h;
                                        for pair in pts_for_canvas.windows(2) {
                                            let x0 = map_x(pair[0].0);
                                            let y0 = map_y(pair[0].1);
                                            let x1 = map_x(pair[1].0);
                                            let y1 = map_y(pair[1].1);

                                            if x1 > x0 {
                                                window.paint_quad(fill(
                                                    Bounds::from_corners(
                                                        point(px(x0), px(y0)),
                                                        point(px(x1), px(bottom_y)),
                                                    ),
                                                    rgba(0x66c0f418),
                                                ));
                                                window.paint_quad(fill(
                                                    Bounds::from_corners(
                                                        point(px(x0), px(y0 - 1.0)),
                                                        point(px(x1), px(y0 + 1.0)),
                                                    ),
                                                    rgb(STEAM_BLUE),
                                                ));
                                            }

                                            let vy0 = y0.min(y1);
                                            let vy1 = y0.max(y1);
                                            if vy1 - vy0 > 0.5 {
                                                window.paint_quad(fill(
                                                    Bounds::from_corners(
                                                        point(px(x1 - 1.0), px(vy0)),
                                                        point(px(x1 + 1.0), px(vy1)),
                                                    ),
                                                    rgb(STEAM_BLUE),
                                                ));
                                            }
                                        }

                                        // Record marker (gold square dot)
                                        for &(ts, c, is_rec) in &pts_for_canvas {
                                            if is_rec {
                                                let rx = map_x(ts);
                                                let ry = map_y(c);
                                                window.paint_quad(fill(
                                                    Bounds::from_corners(
                                                        point(px(rx - 4.0), px(ry - 4.0)),
                                                        point(px(rx + 4.0), px(ry + 4.0)),
                                                    ),
                                                    rgb(STEAM_STAR_GOLD),
                                                ));
                                            }
                                        }

                                        // Current price marker (lime square dot)
                                        if let Some(&(ts, c, _)) = pts_for_canvas.last() {
                                            let cx_p = map_x(ts);
                                            let cy_p = map_y(c);
                                            window.paint_quad(fill(
                                                Bounds::from_corners(
                                                    point(px(cx_p - 4.0), px(cy_p - 4.0)),
                                                    point(px(cx_p + 4.0), px(cy_p + 4.0)),
                                                ),
                                                rgb(STEAM_SALE_LIME),
                                            ));
                                        }

                                        // Interactive hover crosshair + active dot
                                        if let Some((h_ts, h_cents)) = hover_for_canvas {
                                            let hx = map_x(h_ts);
                                            let hy = map_y(h_cents);
                                            window.paint_quad(fill(
                                                Bounds::from_corners(
                                                    point(px(hx), px(top)),
                                                    point(px(hx + 1.0), px(top + h)),
                                                ),
                                                rgba(0xffffff44),
                                            ));
                                            window.paint_quad(fill(
                                                Bounds::from_corners(
                                                    point(px(hx - 4.5), px(hy - 4.5)),
                                                    point(px(hx + 4.5), px(hy + 4.5)),
                                                ),
                                                rgb(STEAM_TEXT),
                                            ));
                                        }
                                    },
                                )
                                .w_full()
                                .h_full(),
                            ),
                    ),
            )
            // X-axis dates + Legend
            .child(
                div()
                    .w_full()
                    .pl(px(74.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(rgb(STEAM_TEXT_MUTED))
                            .child(left_date),
                    )
                    .when_some(record_date, |row, d| {
                        row.child(
                            div()
                                .text_size(px(10.0))
                                .text_color(rgb(STEAM_STAR_GOLD))
                                .child(d),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(rgb(STEAM_TEXT_MUTED))
                            .child(right_date),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .pt(px(2.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .child(div().w(px(10.0)).h(px(2.0)).bg(rgb(STEAM_BLUE)))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(leg_steam),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .child(div().w(px(7.0)).h(px(7.0)).bg(rgb(STEAM_STAR_GOLD)))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(leg_record),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .child(div().w(px(7.0)).h(px(7.0)).bg(rgb(STEAM_SALE_LIME)))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                    .child(leg_now),
                            ),
                    ),
            )
            .into_any_element()
    }

    /// Rebuilt Game Detail Popup — clean, sharp Steam-native layout with interactive SteamDB-style price chart.
    fn render_game_detail_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(appid) = self.detail_modal_appid else {
            return deferred(div()).with_priority(10);
        };
        let Some(game) = self.state.games.iter().find(|g| g.appid == appid) else {
            return deferred(div()).with_priority(10);
        };

        let lang = self.lang();
        let currency = self.currency();
        let usd_rate = self.state.usd_to_brl;
        let is_fav = game.is_favorite;
        let is_planned = self.planned_appids.contains(&appid);
        let is_new_record = game.price.is_new_historical_record(usd_rate);
        let is_best_ever = game.price.is_at_historical_low(usd_rate);
        let verdict = game.purchase_verdict(usd_rate);
        let hist_low = game.price.display_historical_low(currency, usd_rate);
        let ext_deal = game
            .price
            .cheaper_external_deal(usd_rate)
            .map(|(s, c, d)| (s.to_string(), c, currency.format_cents(c), d.to_string()));

        let (
            lbl_chart,
            lbl_record,
            lbl_no_record,
            lbl_verdict,
            lbl_no_sale,
            btn_fav,
            btn_cart_add,
            btn_cart_in,
            btn_open_steam,
        ) = match lang {
            AppLanguage::PtBr => (
                "HISTÓRICO DE PREÇOS",
                "RECORDE HISTÓRICO",
                "Sem registro",
                "VEREDITO",
                "Fora de promoção — aguarde uma Steam Sale.",
                if is_fav { "Favoritado" } else { "Favoritar" },
                "Adicionar ao carrinho",
                "No carrinho ✓",
                "Abrir na Steam",
            ),
            AppLanguage::EsEs => (
                "HISTORIAL DE PRECIOS",
                "RÉCORD HISTÓRICO",
                "Sin registro",
                "VEREDICTO",
                "Sin oferta — espera a la próxima rebaja.",
                "Favorito",
                "Añadir al Carrito",
                "En el Carrito ✓",
                "Abrir en Steam",
            ),
            AppLanguage::JaJp => (
                "価格履歴グラフ",
                "過去最安値",
                "データなし",
                "買い時判定",
                "現在セール対象外です。",
                if is_fav { "お気に入り済" } else { "お気に入り" },
                "カートに追加",
                "カート内 ✓",
                "Steamで開く",
            ),
            _ => (
                "PRICE HISTORY",
                "ALL-TIME LOW",
                "No record",
                "VERDICT",
                "Not on sale — wait for the next Steam Sale.",
                if is_fav { "Favorited" } else { "Favorite" },
                "Add to Cart",
                "In Cart ✓",
                "Open in Steam",
            ),
        };

        let accent_color = if is_new_record {
            rgb(STEAM_STAR_GOLD)
        } else if is_best_ever {
            rgb(STEAM_BLUE)
        } else {
            rgb(STEAM_BLUE_BTN)
        };

        let (v_bg, v_fg, v_label, v_desc) = match verdict {
            Some(v @ PurchaseVerdict::BuyNow) => (
                rgba(0x10d99626),
                rgb(STEAM_TARGET_MINT),
                Some(v.label(lang)),
                v.description(lang, game.price.historical_max_discount),
            ),
            Some(v @ PurchaseVerdict::GoodDeal) => (
                rgba(0x66c0f422),
                rgb(STEAM_BLUE),
                Some(v.label(lang)),
                v.description(lang, game.price.historical_max_discount),
            ),
            Some(v @ PurchaseVerdict::Wait) => (
                rgba(0xf5c51822),
                rgb(STEAM_STAR_GOLD),
                Some(v.label(lang)),
                v.description(lang, game.price.historical_max_discount),
            ),
            None => (
                rgba(0x00000000),
                rgb(STEAM_TEXT_MUTED),
                None,
                lbl_no_sale.to_string(),
            ),
        };

        deferred(
            div()
                .id("detail-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12d8))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_close_detail_modal))
                .child(
                    div()
                        .id("detail-modal-dialog")
                        .w(px(600.0))
                        .max_h(relative(0.90))
                        .flex()
                        .flex_col()
                        .bg(rgb(STEAM_BG))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_click(|_ev, _w, cx| cx.stop_propagation())
                        .child(div().w_full().h(px(3.0)).flex_shrink_0().bg(accent_color))
                        // Hero Header: Cover + Title + Verdict + Close
                        .child(
                            div()
                                .w_full()
                                .p(px(18.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_TOPBAR))
                                .flex()
                                .flex_row()
                                .items_start()
                                .gap(px(16.0))
                                .child(if let Some(ref path) = game.cover_path {
                                    div()
                                        .w(px(200.0))
                                        .h(px(94.0))
                                        .flex_shrink_0()
                                        .overflow_hidden()
                                        .bg(rgb(STEAM_INPUT_BG))
                                        .child(
                                            img(path.clone())
                                                .w(px(200.0))
                                                .h(px(94.0))
                                                .object_fit(ObjectFit::Cover),
                                        )
                                        .into_any_element()
                                } else {
                                    div()
                                        .w(px(200.0))
                                        .h(px(94.0))
                                        .flex_shrink_0()
                                        .bg(rgb(STEAM_INPUT_BG))
                                        .into_any_element()
                                })
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .h(px(94.0))
                                        .flex()
                                        .flex_col()
                                        .justify_between()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_start()
                                                .justify_between()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .text_base()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT))
                                                        .child(game.display_name()),
                                                )
                                                .child(
                                                    div()
                                                        .id("btn-close-detail-modal")
                                                        .w(px(26.0))
                                                        .h(px(26.0))
                                                        .flex_shrink_0()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .hover(|s| {
                                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                                .text_color(rgb(STEAM_TEXT))
                                                        })
                                                        .cursor_pointer()
                                                        .text_sm()
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .on_click(cx.listener(
                                                            Self::on_close_detail_modal,
                                                        ))
                                                        .child("×"),
                                                ),
                                        )
                                        // Price + Primary Steam CTA right in Hero
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(10.0))
                                                .child(Self::render_steam_price_box(
                                                    game, lang, currency, usd_rate,
                                                ))
                                                .child(
                                                    div()
                                                        .id("detail-btn-open-steam")
                                                        .h(px(36.0))
                                                        .px(px(14.0))
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(7.0))
                                                        .bg(rgb(STEAM_BLUE_BTN))
                                                        .hover(|s| {
                                                            s.bg(rgb(STEAM_BLUE_BTN_HOVER))
                                                        })
                                                        .cursor_pointer()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT))
                                                        .on_click(cx.listener(
                                                            move |this, _ev, _w, cx| {
                                                                this.open_game_in_steam(appid, cx);
                                                            },
                                                        ))
                                                        .child(
                                                            svg()
                                                                .path("icons/steam.svg")
                                                                .size(px(14.0))
                                                                .text_color(rgb(STEAM_TEXT)),
                                                        )
                                                        .child(btn_open_steam),
                                                ),
                                        ),
                                ),
                        )
                        // Scrollable Body
                        .child(
                            div()
                                .id("detail-modal-body-scroll")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .p(px(18.0))
                                .flex()
                                .flex_col()
                                .gap(px(16.0))
                                // Cheaper Official Store highlight bar (when available)
                                .when_some(
                                    ext_deal,
                                    |body, (store, ext_cents, ext_price_str, deal_id)| {
                                        let diff_str = game
                                            .price
                                            .current_cents
                                            .filter(|&sc| sc > ext_cents)
                                            .map(|sc| currency.format_cents(sc - ext_cents));
                                        body.child(
                                            div()
                                                .w_full()
                                                .px(px(14.0))
                                                .py(px(10.0))
                                                .bg(rgb(0x122925))
                                                .border_l(px(3.0))
                                                .border_color(rgb(STEAM_TARGET_MINT))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(12.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_TARGET_MINT))
                                                                .child(format!(
                                                                    "{} ~{}",
                                                                    store, ext_price_str
                                                                )),
                                                        )
                                                        .when_some(diff_str, |col, diff| {
                                                            col.child(
                                                                div()
                                                                    .text_xs()
                                                                    .text_color(rgb(STEAM_TEXT_SEC))
                                                                    .child(format!(
                                                                        "-{} vs Steam",
                                                                        diff
                                                                    )),
                                                            )
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .id("detail-open-ext-store")
                                                        .h(px(30.0))
                                                        .px(px(12.0))
                                                        .flex_shrink_0()
                                                        .flex()
                                                        .items_center()
                                                        .bg(rgb(STEAM_TARGET_MINT))
                                                        .hover(|s| s.opacity(0.9))
                                                        .cursor_pointer()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(0x0b1f1a))
                                                        .on_click(move |_ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            cx.open_url(&format!(
                                                                "https://www.cheapshark.com/redirect?dealID={}",
                                                                deal_id
                                                            ));
                                                        })
                                                        .child(format!("↗ {}", store)),
                                                ),
                                        )
                                    },
                                )
                                // SteamDB-style Price History Chart
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                .child(lbl_chart),
                                        )
                                        .child(self.render_price_history_chart(game, cx)),
                                )
                                // Clean 2-column metrics strip (Record | Verdict)
                                .child(
                                    div()
                                        .w_full()
                                        .p(px(14.0))
                                        .bg(rgb(0x223346))
                                        .flex()
                                        .flex_row()
                                        .items_start()
                                        .gap(px(16.0))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(lbl_record),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(if is_new_record {
                                                            rgb(STEAM_STAR_GOLD)
                                                        } else if is_best_ever {
                                                            rgb(STEAM_BLUE)
                                                        } else {
                                                            rgb(STEAM_TEXT)
                                                        })
                                                        .child(hist_low.unwrap_or_else(|| {
                                                            lbl_no_record.to_string()
                                                        })),
                                                ),
                                        )
                                        .child(div().w(px(1.0)).h(px(40.0)).bg(rgb(0x314a63)))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(STEAM_TEXT_MUTED))
                                                                .child(lbl_verdict),
                                                        )
                                                        .when_some(v_label, |row, lbl| {
                                                            row.child(
                                                                div()
                                                                    .px(px(6.0))
                                                                    .py(px(1.0))
                                                                    .bg(v_bg)
                                                                    .text_xs()
                                                                    .font_weight(FontWeight::BOLD)
                                                                    .text_color(v_fg)
                                                                    .child(lbl),
                                                            )
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .child(v_desc),
                                                ),
                                        ),
                                ),
                        )
                        // Clean Flat Steam Footer Actions
                        .child(
                            div()
                                .px(px(18.0))
                                .py(px(12.0))
                                .flex_shrink_0()
                                .bg(rgb(STEAM_TOPBAR))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .id("detail-btn-fav")
                                                .h(px(32.0))
                                                .px(px(12.0))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .bg(if is_fav {
                                                    rgba(0xf5c51824)
                                                } else {
                                                    rgb(STEAM_BTN_SEC)
                                                })
                                                .hover(|s| s.bg(rgb(STEAM_BTN_SEC_HOVER)))
                                                .cursor_pointer()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(if is_fav {
                                                    rgb(STEAM_STAR_GOLD)
                                                } else {
                                                    rgb(STEAM_TEXT_SEC)
                                                })
                                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                    this.toggle_favorite(appid, cx);
                                                }))
                                                .child(if is_fav { "★" } else { "☆" })
                                                .child(btn_fav),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("detail-btn-cart")
                                        .h(px(32.0))
                                        .px(px(14.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .bg(if is_planned {
                                            rgb(STEAM_GREEN_BTN)
                                        } else {
                                            rgb(STEAM_BTN_SEC)
                                        })
                                        .hover(|s| {
                                            if is_planned {
                                                s.bg(rgb(STEAM_GREEN_BTN_HOVER))
                                            } else {
                                                s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                            }
                                        })
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(if is_planned {
                                            rgb(0xd2efa9)
                                        } else {
                                            rgb(STEAM_TEXT)
                                        })
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.toggle_planned_game(appid, cx);
                                        }))
                                        .child(
                                            svg()
                                                .path("icons/cart.svg")
                                                .size(px(13.0))
                                                .text_color(if is_planned {
                                                    rgb(STEAM_SALE_LIME)
                                                } else {
                                                    rgb(STEAM_TEXT)
                                                }),
                                        )
                                        .child(if is_planned {
                                            btn_cart_in
                                        } else {
                                            btn_cart_add
                                        }),
                                ),
                        )
                        .with_animation(
                            "detail-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "detail-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(10)
    }
}

impl Render for WishlistApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let viewport_width = f32::from(window.viewport_size().width);
        let columns: usize = if viewport_width >= 960.0 { 2 } else { 1 };
        let usd_rate = self.state.usd_to_brl;

        let search_query = self.list_filter_input.value.trim().to_lowercase();
        let max_budget_cents = parse_price_to_cents(&self.budget_input.value, self.currency());

        let mut filtered_games: Vec<WishlistGame> = self
            .state
            .games
            .iter()
            .filter(|g| match self.filter {
                FilterMode::All => true,
                FilterMode::Favorites => g.is_favorite,
                FilterMode::OnSaleOnly => g.price.is_on_sale(),
                FilterMode::NewRecord => g.price.is_new_historical_record(usd_rate),
                FilterMode::HistoricalLow => g.price.is_at_historical_low(usd_rate),
                FilterMode::DeepDiscount50 => g.price.discount_percent >= 50,
                FilterMode::ExcellentDiscount75 => g.price.discount_percent >= 75,
                FilterMode::ManualOnly => g.source == GameSource::Manual,
                FilterMode::FreeOnly => g.price.is_free,
            })
            .filter(|g| {
                if let Some(budget) = max_budget_cents {
                    if g.price.is_free {
                        true
                    } else {
                        g.price
                            .current_cents
                            .map(|c| c <= budget)
                            .unwrap_or(false)
                    }
                } else {
                    true
                }
            })
            .filter(|g| {
                if search_query.is_empty() {
                    true
                } else {
                    g.display_name().to_lowercase().contains(&search_query)
                }
            })
            .cloned()
            .collect();

        match self.sort {
            SortMode::WishlistOrder => {}
            SortMode::NameAsc => {
                filtered_games.sort_by(|a, b| {
                    a.display_name()
                        .to_lowercase()
                        .cmp(&b.display_name().to_lowercase())
                });
            }
            SortMode::NameDesc => {
                filtered_games.sort_by(|a, b| {
                    b.display_name()
                        .to_lowercase()
                        .cmp(&a.display_name().to_lowercase())
                });
            }
            SortMode::LowestPrice => {
                filtered_games.sort_by(|a, b| {
                    let pa = if a.price.is_free {
                        0
                    } else {
                        a.price.current_cents.unwrap_or(u64::MAX)
                    };
                    let pb = if b.price.is_free {
                        0
                    } else {
                        b.price.current_cents.unwrap_or(u64::MAX)
                    };
                    pa.cmp(&pb).then_with(|| a.appid.cmp(&b.appid))
                });
            }
            SortMode::HighestPrice => {
                filtered_games.sort_by(|a, b| {
                    let pa = if a.price.is_free {
                        0
                    } else {
                        a.price.current_cents.unwrap_or(0)
                    };
                    let pb = if b.price.is_free {
                        0
                    } else {
                        b.price.current_cents.unwrap_or(0)
                    };
                    pb.cmp(&pa).then_with(|| a.appid.cmp(&b.appid))
                });
            }
            SortMode::BiggestDiscount => {
                filtered_games.sort_by(|a, b| {
                    b.price
                        .discount_percent
                        .cmp(&a.price.discount_percent)
                        .then_with(|| a.appid.cmp(&b.appid))
                });
            }
            SortMode::BestEverFirst => {
                filtered_games.sort_by(|a, b| {
                    let rank = |g: &WishlistGame| -> u8 {
                        if g.price.is_new_historical_record(usd_rate) {
                            2
                        } else if g.price.is_at_historical_low(usd_rate) {
                            1
                        } else {
                            0
                        }
                    };
                    rank(b)
                        .cmp(&rank(a))
                        .then_with(|| b.price.discount_percent.cmp(&a.price.discount_percent))
                        .then_with(|| a.appid.cmp(&b.appid))
                });
            }
        }

        let body_content = if filtered_games.is_empty() && self.is_syncing {
            let placeholders: Vec<u64> = (1..=6).collect();
            div()
                .w_full()
                .grid()
                .grid_cols(columns as u16)
                .gap(px(12.0))
                .children(placeholders.into_iter().map(|id| self.render_skeleton_card(id)))
                .into_any_element()
        } else if filtered_games.is_empty() {
            let (empty_title, empty_sub) = if self.state.games.is_empty() {
                match lang {
                    AppLanguage::PtBr => (
                        "Sua Waitlist está vazia",
                        "Busque jogos na barra acima para adicionar — ou clique em \"SINCRONIZAR CONTA\".",
                    ),
                    AppLanguage::EsEs => (
                        "Tu Waitlist está vacía",
                        "Busca juegos arriba para añadirlos — o haz clic en \"SINCRONIZAR CUENTA\".",
                    ),
                    AppLanguage::JaJp => (
                        "Waitlistは空です",
                        "上の検索バーからゲームを追加するか、「アカウント同期」をクリックしてください。",
                    ),
                    _ => (
                        "Your Waitlist is empty",
                        "Search for games above to add them — or click \"SYNC ACCOUNT\".",
                    ),
                }
            } else {
                match lang {
                    AppLanguage::PtBr => (
                        "Nenhum jogo encontrado com este filtro",
                        "Altere o filtro acima para ver sua Waitlist.",
                    ),
                    AppLanguage::EsEs => (
                        "No se encontraron juegos con este filtro",
                        "Cambia el filtro arriba para ver tu Waitlist.",
                    ),
                    AppLanguage::JaJp => (
                        "一致するゲームがありません",
                        "上のフィルターを変更してください。",
                    ),
                    _ => (
                        "No games match this filter",
                        "Change the filter above to see your Waitlist.",
                    ),
                }
            };

            div()
                .w_full()
                .py(px(72.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(STEAM_TEXT_SEC))
                        .child(empty_title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(STEAM_TEXT_MUTED))
                        .child(empty_sub),
                )
                .into_any_element()
        } else {
            let mut cards = Vec::with_capacity(filtered_games.len());
            for game in &filtered_games {
                cards.push(self.render_game_card(game, cx).into_any_element());
            }

            div()
                .w_full()
                .grid()
                .grid_cols(columns as u16)
                .gap(px(12.0))
                .children(cards)
                .into_any_element()
        };

        let has_open_dropdown = self.open_menu != OpenMenu::None;

        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(STEAM_BG))
            .text_color(rgb(STEAM_TEXT_SEC))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_this, _ev, window, cx| {
                    window.blur();
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _w, cx| {
                if let Some((start_mouse_y, start_scroll_y)) = this.vscroll_drag {
                    let cur_bounds = this.main_scroll.bounds();
                    let max_y: f32 = this.main_scroll.max_offset().height.into();
                    let view_h: f32 = cur_bounds.size.height.into();
                    if max_y > 1.0 && view_h > 20.0 {
                        let track_h = (view_h - 8.0).max(20.0);
                        let thumb_h = ((view_h / (view_h + max_y)) * track_h).clamp(32.0, track_h);
                        let travel = (track_h - thumb_h).max(1.0);
                        let delta_mouse = f32::from(ev.position.y) - start_mouse_y;
                        let next_y = (start_scroll_y + (delta_mouse / travel) * max_y).clamp(0.0, max_y);
                        let cur_off = this.main_scroll.offset();
                        this.main_scroll.set_offset(point(cur_off.x, px(-next_y)));
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if this.vscroll_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if this.vscroll_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(self.render_header(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_row()
                    .overflow_hidden()
                    .child(
                        div()
                            .id("wishlist-scroll-area")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.main_scroll)
                            .on_scroll_wheel(cx.listener(|_this, _ev, _w, cx| {
                                cx.notify();
                            }))
                            .p(px(18.0))
                            .child(match self.active_page {
                                ActivePage::Waitlist => body_content,
                                ActivePage::Cart => self.render_cart_page(cx).into_any_element(),
                                ActivePage::Settings => self.render_settings_page(cx).into_any_element(),
                            }),
                    )
                    .child(self.render_vertical_scrollbar(cx)),
            )
            .when(has_open_dropdown, |el| {
                el.child(
                    deferred(
                        div()
                            .id("dropdown-dismiss-backdrop")
                            .occlude()
                            .absolute()
                            .inset_0()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.open_menu = OpenMenu::None;
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            ),
                    )
                    .with_priority(1),
                )
            })
            .when(self.show_add_game_modal, |el| {
                el.child(self.render_add_game_modal(window, cx))
            })
            .when(self.show_steam_modal, |el| {
                el.child(self.render_steam_modal(window, cx))
            })
            .when(self.show_clear_modal, |el| {
                el.child(self.render_clear_modal(cx))
            })
            .when(self.show_welcome_modal, |el| {
                el.child(self.render_welcome_modal(cx))
            })
            .when(self.show_update_modal, |el| {
                el.child(self.render_update_modal(cx))
            })
            .when(self.detail_modal_appid.is_some(), |el| {
                el.child(self.render_game_detail_modal(cx))
            })
            .when(self.pending_remove_game.is_some(), |el| {
                el.child(self.render_remove_synced_modal(cx))
            })
    }
}
