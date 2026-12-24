use crate::api::{self, SteamSearchResult};
use crate::models::{
    AppLanguage, AppState, GameSource, LoadStatus, NotificationMode, WishlistGame,
};
use crate::storage::Storage;
use crate::system;
use crate::text_input::TextInputState;
use chrono::Utc;
use directories::UserDirs;
use gpui::{
    deferred, div, img, prelude::*, px, relative, rgb, rgba, svg, Animation, AnimationExt,
    ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight, KeyDownEvent, Length,
    MouseButton, ObjectFit, PathPromptOptions, Pixels, SharedString, Task, Window,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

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
const STEAM_PRICE_BOX: u32 = 0x344654;
const STEAM_PRICE_STRIKE: u32 = 0x738895;
const STEAM_PRICE_NORMAL: u32 = 0xacdbf5;
const STEAM_TEXT: u32 = 0xffffff;
const STEAM_TEXT_SEC: u32 = 0xc6d4df;
const STEAM_TEXT_MUTED: u32 = 0x8f98a0;
const STEAM_STAR_GOLD: u32 = 0xf5c518;
const STEAM_DANGER_BG: u32 = 0x5c1f24;
const STEAM_DANGER_HOVER: u32 = 0x7a272e;
const STEAM_DANGER_BORDER: u32 = 0xc93b46;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterMode {
    All,
    Favorites,
    OnSaleOnly,
    HistoricalLow,
    DeepDiscount50,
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

            (FilterMode::HistoricalLow, AppLanguage::PtBr) => "Melhor preço",
            (FilterMode::HistoricalLow, AppLanguage::EsEs) => "Mejor precio",
            (FilterMode::HistoricalLow, AppLanguage::JaJp) => "最安値",
            (FilterMode::HistoricalLow, _) => "Best Price",

            (FilterMode::DeepDiscount50, AppLanguage::PtBr) => "Desconto ≥ 50%",
            (FilterMode::DeepDiscount50, AppLanguage::EsEs) => "Descuento ≥ 50%",
            (FilterMode::DeepDiscount50, AppLanguage::JaJp) => "50%オフ以上",
            (FilterMode::DeepDiscount50, _) => "50%+ Off",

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
}

struct GameFetchResult {
    appid: u64,
    details: Result<api::SteamAppDetails, String>,
    cover_path: Option<PathBuf>,
    historical_low: Option<api::HistoricalLowInfo>,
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
        .when(rounded, |el| el.rounded_sm())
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
    // Modal input: live Steam Store search to add or remove games
    steam_search_input: TextInputState,
    search_results: Vec<SteamSearchResult>,
    is_searching: bool,
    search_task: Option<Task<()>>,
    steam_input: TextInputState,
    show_add_game_modal: bool,
    show_steam_modal: bool,
    show_settings_modal: bool,
    show_clear_modal: bool,
    pending_remove_game: Option<(u64, String)>,
    filter: FilterMode,
    sort: SortMode,
    open_menu: OpenMenu,
    is_syncing: bool,
    status_message: Option<String>,
    error_message: Option<String>,
    progress_done: usize,
    progress_total: usize,
    sync_task: Option<Task<()>>,
    auto_refresh_task: Option<Task<()>>,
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

        let mut app = Self {
            storage,
            state,
            list_filter_input: TextInputState::new(String::new(), cx.focus_handle()),
            steam_search_input: TextInputState::new(String::new(), cx.focus_handle()),
            search_results: Vec::new(),
            is_searching: false,
            search_task: None,
            steam_input: TextInputState::new(steam_id, cx.focus_handle()),
            show_add_game_modal: false,
            show_steam_modal: false,
            show_settings_modal: false,
            show_clear_modal: false,
            pending_remove_game: None,
            filter: FilterMode::All,
            sort: SortMode::WishlistOrder,
            open_menu: OpenMenu::None,
            is_syncing: false,
            status_message: None,
            error_message: None,
            progress_done: 0,
            progress_total: 0,
            sync_task: None,
            auto_refresh_task: None,
        };

        if has_pending && !app.state.games.is_empty() {
            app.resume_pending_games(cx);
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
        self.search_results.clear();
        self.persist_state();

        if !self.state.games.is_empty() {
            self.refresh_prices_fast(false, cx);
        } else {
            self.status_message = Some(format!(
                "{} {} ({})",
                lang.flag(),
                lang.country_label(),
                lang.currency_code()
            ));
            cx.notify();
        }
    }

    // --- Settings Modal (Notifications, Launch at Login) ---

    fn on_open_settings_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = OpenMenu::None;
        self.show_settings_modal = true;
        cx.notify();
    }

    fn on_close_settings_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_settings_modal = false;
        cx.notify();
    }

    fn set_notification_mode(&mut self, mode: NotificationMode, cx: &mut Context<Self>) {
        self.state.notification_mode = mode;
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

    // --- Local Waitlist Search Input (toolbar) ---

    fn on_list_filter_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.show_clear_modal
            || self.show_steam_modal
            || self.show_settings_modal
            || self.show_add_game_modal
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
                .spawn(async move { api::search_steam_games(&q, lang) })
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
            let fetched = cx
                .background_executor()
                .spawn(async move {
                    let rate = if need_rate {
                        api::fetch_usd_exchange_rate(lang)
                    } else {
                        None
                    };
                    let details =
                        api::fetch_steam_app_details(appid, lang).map_err(|e| e.to_string());
                    let mut cover_path = None;
                    let mut title_for_hist = fallback_title;
                    if let Ok(ref det) = details {
                        title_for_hist = det.name.clone();
                        if let Some(ref url) = det.header_image {
                            if let Ok(bytes) = api::download_cover_image(url) {
                                if let Ok(saved) = storage.save_cover(appid, &bytes) {
                                    cover_path = Some(saved);
                                }
                            }
                        }
                    }
                    let historical_low = api::fetch_historical_low(appid, Some(&title_for_hist))
                        .ok()
                        .flatten();
                    (
                        rate,
                        GameFetchResult {
                            appid,
                            details,
                            cover_path,
                            historical_low,
                        },
                    )
                })
                .await;

            let _ = this.update(&mut *cx, |app, cx| {
                if let Some(rate) = fetched.0 {
                    app.state.usd_to_brl = Some(rate);
                }
                Self::apply_game_fetch_result(app, fetched.1);
                app.state.last_updated_at = Some(Utc::now());
                app.persist_state();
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
        self.steam_input.set_value(self.state.steam_id.clone());
        self.show_steam_modal = true;
        window.focus(&self.steam_input.focus);
        cx.notify();
    }

    fn on_close_steam_modal(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_steam_modal = false;
        cx.notify();
    }

    fn on_unlink_steam_account(
        &mut self,
        _event: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.steam_id.clear();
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

        let is_same_account = app.state.steam_id == steam_id;
        for game in app.state.games.drain(..) {
            if game.source == GameSource::Manual {
                manual_order.push(game.appid);
                manual_by_id.insert(game.appid, game);
            } else if is_same_account {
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
        self.show_steam_modal = false;
        self.is_syncing = true;
        self.error_message = None;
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
            let wishlist_res = cx
                .background_executor()
                .spawn(async move {
                    let wishlist = api::fetch_wishlist(&sid_clone);
                    let rate = api::fetch_usd_exchange_rate(lang);
                    (wishlist, rate)
                })
                .await;

            let (raw_items, usd_rate) = match wishlist_res {
                (Ok(items), rate) => (items, rate),
                (Err(err), _) => {
                    let _ = this.update(&mut *cx, |app, cx| {
                        app.is_syncing = false;
                        app.status_message = None;
                        app.error_message = Some(err.to_string());
                        cx.notify();
                    });
                    return;
                }
            };

            let targets: Vec<u64> = match this.update(&mut *cx, |app, cx| {
                if let Some(rate) = usd_rate {
                    app.state.usd_to_brl = Some(rate);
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

            Self::run_progressive_enrichment(this, cx, storage, targets, lang).await;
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
        self.progress_done = 0;
        self.progress_total = self.state.games.len();
        self.status_message = Some(match (lang, is_auto) {
            (AppLanguage::PtBr, true) => "Auto-atualização: sincronizando...".to_string(),
            (AppLanguage::PtBr, false) => {
                format!("Atualizando preços ({})...", lang.currency_code())
            }
            (AppLanguage::EsEs, true) => "Auto-actualización: sincronizando...".to_string(),
            (AppLanguage::EsEs, false) => {
                format!("Actualizando precios ({})...", lang.currency_code())
            }
            (AppLanguage::JaJp, _) => format!("更新中 ({})...", lang.currency_code()),
            (_, true) => "Auto-refresh: syncing...".to_string(),
            (_, false) => format!("Updating prices ({})...", lang.currency_code()),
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
                    let rate = api::fetch_usd_exchange_rate(lang);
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
                    .spawn(async move { api::fetch_batch_prices(&ids, lang) })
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
                                game.last_fetched_at = Some(Utc::now());

                                let now_on_sale = game.price.is_on_sale();
                                let now_best = game.price.is_at_historical_low(rate);
                                let price_dropped = match (prev_cents, game.price.current_cents) {
                                    (Some(old), Some(new)) => new < old,
                                    _ => false,
                                };

                                let should_notify = match notif_mode {
                                    NotificationMode::Off => false,
                                    NotificationMode::OnAnySale => {
                                        (!was_on_sale && now_on_sale)
                                            || (now_on_sale && price_dropped)
                                    }
                                    NotificationMode::OnBestPriceOnly => {
                                        (!was_best && now_best) || (now_best && price_dropped)
                                    }
                                };

                                if should_notify {
                                    notified_games.push((
                                        game.display_name(),
                                        game.price.display_current_price(lang),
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

            // Stage 2: Enrich any newly added / pending games
            if !pending_ids.is_empty() {
                Self::run_progressive_enrichment(this, cx, storage, pending_ids, lang).await;
            } else {
                let _ = this.update(&mut *cx, |app, cx| {
                    app.is_syncing = false;
                    app.state.last_updated_at = Some(Utc::now());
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
            }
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
        let keep_notif = self.state.notification_mode;
        let keep_login = self.state.launch_at_login;

        self.sync_task = None;
        self.is_syncing = false;
        self.show_clear_modal = false;
        self.open_menu = OpenMenu::None;
        self.state = AppState {
            auto_refresh_minutes: keep_interval,
            language: keep_lang,
            notification_mode: keep_notif,
            launch_at_login: keep_login,
            ..Default::default()
        };
        self.steam_input.clear();
        self.filter = FilterMode::All;
        self.sort = SortMode::WishlistOrder;
        self.progress_done = 0;
        self.progress_total = 0;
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
        self.is_syncing = true;
        self.error_message = None;
        self.progress_done = 0;
        self.progress_total = targets.len();

        let storage = self.storage.clone();
        self.sync_task = Some(cx.spawn(async move |this, cx| {
            Self::run_progressive_enrichment(this, cx, storage, targets, lang).await;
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
                    new_price.lowest_observed_cents =
                        match (prev_lowest_observed, new_price.current_cents) {
                            (Some(a), Some(b)) => Some(a.min(b)),
                            (Some(a), None) => Some(a),
                            (None, Some(b)) => Some(b),
                            (None, None) => None,
                        };

                    if let Some(hist) = result.historical_low {
                        new_price.historical_low_usd = hist.price_usd.or(prev_hist_usd);
                        new_price.historical_max_discount =
                            hist.max_discount_percent.or(prev_hist_max_disc);
                        new_price.historical_low_date = hist.date.or(prev_hist_date);
                    } else {
                        new_price.historical_low_usd = prev_hist_usd;
                        new_price.historical_max_discount = prev_hist_max_disc;
                        new_price.historical_low_date = prev_hist_date;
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

    async fn run_progressive_enrichment(
        this: gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
        storage: Storage,
        targets: Vec<u64>,
        lang: AppLanguage,
    ) {
        let total = targets.len();

        for (index, appid) in targets.into_iter().enumerate() {
            let (existing_cover, existing_name) = match this.update(&mut *cx, |app, cx| {
                let mut cover = None;
                let mut name = None;
                if let Some(game) = app.state.games.iter_mut().find(|g| g.appid == appid) {
                    if !matches!(game.status, LoadStatus::Loaded) {
                        game.status = LoadStatus::Loading;
                    }
                    cover = game.cover_path.clone().filter(|p| p.exists());
                    name = game.name.clone();
                }
                app.status_message = Some(format!("{}/{}...", index + 1, total));
                cx.notify();
                (cover, name)
            }) {
                Ok(v) => v,
                Err(_) => return,
            };

            let storage_clone = storage.clone();
            let result: GameFetchResult = cx
                .background_executor()
                .spawn(async move {
                    let details =
                        api::fetch_steam_app_details(appid, lang).map_err(|e| e.to_string());

                    let mut cover_path = existing_cover;
                    let mut title_for_hist = existing_name;
                    if let Ok(ref det) = details {
                        title_for_hist = Some(det.name.clone());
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

                    let historical_low = api::fetch_historical_low(appid, title_for_hist.as_deref())
                        .ok()
                        .flatten();

                    GameFetchResult {
                        appid,
                        details,
                        cover_path,
                        historical_low,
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
                return;
            }

            if index + 1 < total {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
            }
        }

        let _ = this.update(&mut *cx, |app, cx| {
            app.is_syncing = false;
            app.state.last_updated_at = Some(Utc::now());
            app.status_message = None;
            app.persist_state();
            cx.notify();
        });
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
            .rounded_sm()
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
            .child(div().text_xs().text_color(rgb(STEAM_TEXT_MUTED)).child("⌕"))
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
                        .rounded_sm()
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
                        .rounded_sm()
                        .bg(rgb(STEAM_BG))
                        .border_1()
                        .border_color(rgb(STEAM_BORDER))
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
                                        .rounded_sm()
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
                                        .rounded_sm()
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
                                                    .rounded_sm()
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
                                        .rounded_sm()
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
                                                                            .rounded_sm()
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
                                                                            .rounded_sm()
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
                                        .rounded_sm()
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
                    .px(px(9.0))
                    .py(px(5.0))
                    .rounded_sm()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .bg(if is_open { rgb(0x263445) } else { rgb(STEAM_TOPBAR) })
                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(STEAM_TEXT_SEC))
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::Language {
                            OpenMenu::None
                        } else {
                            OpenMenu::Language
                        };
                        cx.notify();
                    }))
                    .child(format!("{} {}", current.flag(), current.short_code()))
                    .child(div().text_color(rgb(STEAM_TEXT_MUTED)).child("▾")),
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
                            .w(px(220.0))
                            .py(px(6.0))
                            .rounded_sm()
                            .bg(rgb(0x232d3b))
                            .border_1()
                            .border_color(rgb(0x3d5c78))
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
                                                    .child(opt.country_label()),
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
                                            .child(opt.currency_code()),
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

    fn render_filter_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let total = self.state.games.len();
        let favs = self.state.favorite_count();
        let on_sale = self.state.on_sale_count();
        let hist_low = self.state.historical_low_count();
        let discount50 = self.state.deep_discount_count();
        let manual = self.state.manual_count();
        let free = self.state.free_count();
        let is_open = self.open_menu == OpenMenu::Filter;
        let active_filter = self.filter;

        let options: [(FilterMode, usize, Option<u32>); 7] = [
            (FilterMode::All, total, None),
            (FilterMode::Favorites, favs, Some(STEAM_STAR_GOLD)),
            (FilterMode::OnSaleOnly, on_sale, Some(STEAM_SALE_LIME)),
            (FilterMode::HistoricalLow, hist_low, Some(STEAM_BLUE)),
            (FilterMode::DeepDiscount50, discount50, Some(STEAM_SALE_LIME)),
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
                    .rounded_sm()
                    .bg(if active_filter != FilterMode::All || is_open {
                        rgb(0x2a475e)
                    } else {
                        rgb(0x1f3145)
                    })
                    .border_1()
                    .border_color(if active_filter != FilterMode::All || is_open {
                        rgb(STEAM_BLUE)
                    } else {
                        rgb(STEAM_BORDER)
                    })
                    .hover(|s| s.bg(rgb(0x2e4c66)).border_color(rgb(STEAM_BLUE)))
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
                            .text_color(match active_filter {
                                FilterMode::Favorites => rgb(STEAM_STAR_GOLD),
                                FilterMode::HistoricalLow => rgb(STEAM_BLUE),
                                FilterMode::OnSaleOnly | FilterMode::DeepDiscount50 => {
                                    rgb(STEAM_SALE_LIME)
                                }
                                _ => rgb(STEAM_TEXT_SEC),
                            })
                            .child(active_filter.label(lang)),
                    )
                    .child(
                        div()
                            .text_color(rgb(STEAM_BLUE))
                            .child(if is_open { "▴" } else { "▾" }),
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
                            .rounded_sm()
                            .bg(rgb(0x232d3b))
                            .border_1()
                            .border_color(rgb(0x3d5c78))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .children(options.into_iter().enumerate().map(|(idx, (mode, count, accent))| {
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
                                                    .text_color(match accent {
                                                        Some(c) if count > 0 => rgb(c),
                                                        _ => rgb(STEAM_TEXT_SEC),
                                                    })
                                                    .child(mode.label(lang)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.0))
                                            .rounded_sm()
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
                    .rounded_sm()
                    .bg(if active_sort != SortMode::WishlistOrder || is_open {
                        rgb(0x2a475e)
                    } else {
                        rgb(0x1f3145)
                    })
                    .border_1()
                    .border_color(if active_sort != SortMode::WishlistOrder || is_open {
                        rgb(STEAM_BLUE)
                    } else {
                        rgb(STEAM_BORDER)
                    })
                    .hover(|s| s.bg(rgb(0x2e4c66)).border_color(rgb(STEAM_BLUE)))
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
                    )
                    .child(
                        div()
                            .text_color(rgb(STEAM_BLUE))
                            .child(if is_open { "▴" } else { "▾" }),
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
                            .rounded_sm()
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

    fn render_auto_refresh_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(
                div()
                    .id("btn-auto-refresh")
                    .h(px(34.0))
                    .px(px(10.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .rounded_sm()
                    .bg(if is_open { rgb(0x2a475e) } else { rgb(0x1f3145) })
                    .border_1()
                    .border_color(if is_open {
                        rgb(STEAM_BLUE)
                    } else {
                        rgb(STEAM_BORDER)
                    })
                    .hover(|s| s.bg(rgb(0x2e4c66)).border_color(rgb(STEAM_BLUE)))
                    .cursor_pointer()
                    .text_xs()
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_menu = if this.open_menu == OpenMenu::AutoRefresh {
                            OpenMenu::None
                        } else {
                            OpenMenu::AutoRefresh
                        };
                        cx.notify();
                    }))
                    .child(div().text_color(rgb(STEAM_TEXT_MUTED)).child("Auto:"))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if current > 0 {
                                rgb(STEAM_BLUE)
                            } else {
                                rgb(STEAM_TEXT_MUTED)
                            })
                            .child(format_interval_short(current)),
                    )
                    .child(
                        div()
                            .text_color(rgb(STEAM_BLUE))
                            .child(if is_open { "▴" } else { "▾" }),
                    ),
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
                            .rounded_sm()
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
        let on_sale = self.state.on_sale_count();
        let hist_low = self.state.historical_low_count();
        let last_updated = self.state.formatted_last_updated();
        let has_steam = !self.state.steam_id.is_empty();

        let summary_text = {
            let mut parts = vec![match lang {
                AppLanguage::PtBr => format!("{} jogos", total),
                AppLanguage::EsEs => format!("{} juegos", total),
                AppLanguage::JaJp => format!("{}件", total),
                _ => format!("{} games", total),
            }];
            if on_sale > 0 {
                parts.push(match lang {
                    AppLanguage::PtBr => format!("{} em promoção", on_sale),
                    AppLanguage::EsEs => format!("{} en oferta", on_sale),
                    AppLanguage::JaJp => format!("セール中 {}", on_sale),
                    _ => format!("{} on sale", on_sale),
                });
            }
            if hist_low > 0 {
                parts.push(match lang {
                    AppLanguage::PtBr => format!("{} melhor preço", hist_low),
                    AppLanguage::EsEs => format!("{} mejor precio", hist_low),
                    AppLanguage::JaJp => format!("最安値 {}", hist_low),
                    _ => format!("{} best price", hist_low),
                });
            }
            parts.join("  ·  ")
        };

        let (
            lbl_steam,
            lbl_add_game,
            lbl_clear,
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
                "LIMPAR",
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
                "VACIAR",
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
                "クリア",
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
                "CLEAR",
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
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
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
                            .child(div().w(px(1.0)).h(px(12.0)).bg(rgb(0x2a3748)))
                            .child(
                                div()
                                    .id("btn-open-steam-import")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded_sm()
                                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if has_steam {
                                        rgb(STEAM_SALE_LIME)
                                    } else {
                                        rgb(STEAM_BLUE)
                                    })
                                    .on_click(cx.listener(Self::on_open_steam_modal))
                                    .child(lbl_steam),
                            )
                            .child(div().w(px(1.0)).h(px(12.0)).bg(rgb(0x2a3748)))
                            .child(
                                div()
                                    .id("btn-import")
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                                    .cursor_pointer()
                                    .text_color(rgb(STEAM_TEXT_SEC))
                                    .on_click(cx.listener(Self::on_import_click))
                                    .child(
                                        svg()
                                            .path("icons/import.svg")
                                            .size(px(15.0))
                                            .text_color(rgb(STEAM_TEXT_SEC)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-export")
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                                    .cursor_pointer()
                                    .text_color(rgb(STEAM_TEXT_SEC))
                                    .on_click(cx.listener(Self::on_export_click))
                                    .child(
                                        svg()
                                            .path("icons/export.svg")
                                            .size(px(15.0))
                                            .text_color(rgb(STEAM_TEXT_SEC)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-open-settings")
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .hover(|s| s.bg(rgb(0x263445)).text_color(rgb(STEAM_TEXT)))
                                    .cursor_pointer()
                                    .text_color(rgb(STEAM_TEXT_SEC))
                                    .on_click(cx.listener(Self::on_open_settings_modal))
                                    .child(
                                        svg()
                                            .path("icons/settings.svg")
                                            .size(px(15.0))
                                            .text_color(rgb(STEAM_TEXT_SEC)),
                                    ),
                            )
                            .when(total > 0, |el| {
                                el.child(div().w(px(1.0)).h(px(12.0)).bg(rgb(0x2a3748)))
                                    .child(
                                        div()
                                            .id("btn-clear-waitlist")
                                            .px(px(9.0))
                                            .py(px(5.0))
                                            .rounded_sm()
                                            .hover(|s| {
                                                s.bg(rgb(STEAM_DANGER_BG))
                                                    .text_color(rgb(0xffb4b4))
                                            })
                                            .cursor_pointer()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(STEAM_TEXT_MUTED))
                                            .on_click(cx.listener(Self::on_open_clear_modal))
                                            .child(lbl_clear),
                                    )
                            }),
                    ),
            )
            .child(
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
                            .child(
                                div()
                                    .id("btn-open-add-game")
                                    .h(px(34.0))
                                    .px(px(12.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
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
                            .child(self.render_auto_refresh_dropdown(cx))
                            .child(
                                div()
                                    .id("btn-refresh")
                                    .h(px(34.0))
                                    .px(px(14.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .bg(rgb(STEAM_GREEN_BTN))
                                    .hover(|s| s.bg(rgb(STEAM_GREEN_BTN_HOVER)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xd2efa9))
                                    .on_click(cx.listener(Self::on_refresh_click))
                                    .child(lbl_refresh),
                            )
                            .when(self.is_syncing, |el| {
                                el.child(
                                    div()
                                        .id("btn-stop")
                                        .h(px(34.0))
                                        .px(px(12.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_sm()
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
                                                .rounded_sm()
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
                            .when_some(self.status_message.clone(), |el, msg| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .min_w_0()
                                        .when(self.is_syncing, |row| {
                                            row.child(
                                                div()
                                                    .w(px(7.0))
                                                    .h(px(7.0))
                                                    .flex_shrink_0()
                                                    .rounded_full()
                                                    .bg(rgb(STEAM_BLUE))
                                                    .with_animation(
                                                        "sync-pulse-dot",
                                                        Animation::new(Duration::from_millis(900))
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
                                        })
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                .overflow_hidden()
                                                .text_ellipsis()
                                                .whitespace_nowrap()
                                                .child(msg),
                                        ),
                                )
                            }),
                    )
                    .when(self.is_syncing && self.progress_total > 0, |el| {
                        let ratio =
                            (self.progress_done as f32 / self.progress_total as f32).clamp(0.0, 1.0);
                        el.child(
                            div()
                                .w_full()
                                .h(px(3.0))
                                .rounded_sm()
                                .bg(rgb(STEAM_INPUT_BG))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(ratio))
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
                                                    Animation::new(Duration::from_millis(1100))
                                                        .repeat(),
                                                    |bar, delta| {
                                                        bar.left(relative(-0.4 + delta * 1.5))
                                                    },
                                                ),
                                        ),
                                ),
                        )
                    })
                    .when_some(self.error_message.clone(), |el, err| {
                        el.child(
                            div()
                                .px(px(12.0))
                                .py(px(7.0))
                                .rounded_sm()
                                .bg(rgb(STEAM_DANGER_BG))
                                .border_1()
                                .border_color(rgb(STEAM_DANGER_BORDER))
                                .text_xs()
                                .text_color(rgb(0xffd0d0))
                                .child(err),
                        )
                    }),
            )
    }

    /// Settings Modal: Price Notifications & Launch at Login
    fn render_settings_modal(&self, _window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let notif = self.state.notification_mode;
        let autostart = self.state.launch_at_login;

        let (
            title,
            sec_notif,
            notif_off,
            notif_sale,
            notif_best,
            btn_test,
            sec_sys,
            autostart_lbl,
            autostart_sub,
            btn_close,
        ) = match lang {
            AppLanguage::PtBr => (
                "CONFIGURAÇÕES",
                "NOTIFICAÇÕES DE PREÇO",
                "Desligadas",
                "Qualquer promoção",
                "Apenas melhor preço",
                "Testar",
                "SISTEMA",
                "Iniciar Waitlist ao ligar o computador",
                "Abre o aplicativo automaticamente no login do sistema.",
                "Fechar",
            ),
            AppLanguage::EsEs => (
                "AJUSTES",
                "NOTIFICACIONES",
                "Desactivadas",
                "Cualquier oferta",
                "Solo mejor precio",
                "Probar",
                "SISTEMA",
                "Iniciar Waitlist al encender el equipo",
                "Abre la aplicación automáticamente al iniciar sesión.",
                "Cerrar",
            ),
            AppLanguage::JaJp => (
                "設定",
                "通知設定",
                "オフ",
                "すべてのセール",
                "最安値のみ",
                "テスト",
                "システム",
                "PC起動時にWaitlistを自動起動",
                "ログイン時にアプリを自動で開きます。",
                "閉じる",
            ),
            _ => (
                "SETTINGS",
                "PRICE NOTIFICATIONS",
                "Off",
                "Any sale",
                "Best price only",
                "Test",
                "SYSTEM",
                "Launch Waitlist at login",
                "Automatically start Waitlist when you turn on your computer.",
                "Close",
            ),
        };

        let notif_options = [
            (NotificationMode::Off, notif_off),
            (NotificationMode::OnAnySale, notif_sale),
            (NotificationMode::OnBestPriceOnly, notif_best),
        ];

        deferred(
            div()
                .id("settings-modal-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x0a0d12cc))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(Self::on_close_settings_modal))
                .child(
                    div()
                        .id("settings-modal-dialog")
                        .w(px(500.0))
                        .rounded_sm()
                        .bg(rgb(STEAM_BG))
                        .border_1()
                        .border_color(rgb(STEAM_BORDER))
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
                                        .id("btn-close-settings")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_sm()
                                        .hover(|s| {
                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                .text_color(rgb(STEAM_TEXT))
                                        })
                                        .cursor_pointer()
                                        .text_sm()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .on_click(cx.listener(Self::on_close_settings_modal))
                                        .child("×"),
                                ),
                        )
                        .child(
                            div()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(18.0))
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
                                                        .child(sec_notif),
                                                )
                                                .child(
                                                    div()
                                                        .id("btn-test-notif")
                                                        .px(px(8.0))
                                                        .py(px(2.0))
                                                        .rounded_sm()
                                                        .bg(rgb(STEAM_BTN_SEC))
                                                        .hover(|s| {
                                                            s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                                .text_color(rgb(STEAM_TEXT))
                                                        })
                                                        .cursor_pointer()
                                                        .text_xs()
                                                        .text_color(rgb(STEAM_TEXT_SEC))
                                                        .on_click(|_ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            system::send_notification(
                                                                "Waitlist",
                                                                "Notificações ativas! Você será avisado quando os preços caírem.",
                                                            );
                                                        })
                                                        .child(btn_test),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .gap(px(8.0))
                                                .children(notif_options.into_iter().enumerate().map(
                                                    |(idx, (mode, label))| {
                                                        let active = notif == mode;
                                                        div()
                                                            .id(SharedString::from(format!(
                                                                "notif-opt-{}",
                                                                idx
                                                            )))
                                                            .flex_1()
                                                            .min_w_0()
                                                            .h(px(34.0))
                                                            .px(px(10.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded_sm()
                                                            .bg(if active {
                                                                rgb(0x2a475e)
                                                            } else {
                                                                rgb(STEAM_SUBHEADER)
                                                            })
                                                            .border_1()
                                                            .border_color(if active {
                                                                rgb(STEAM_BLUE)
                                                            } else {
                                                                rgb(0x233547)
                                                            })
                                                            .hover(|s| {
                                                                s.border_color(rgb(STEAM_BLUE))
                                                            })
                                                            .cursor_pointer()
                                                            .text_xs()
                                                            .font_weight(if active {
                                                                FontWeight::SEMIBOLD
                                                            } else {
                                                                FontWeight::NORMAL
                                                            })
                                                            .text_color(if active {
                                                                rgb(STEAM_TEXT)
                                                            } else {
                                                                rgb(STEAM_TEXT_SEC)
                                                            })
                                                            .on_click(cx.listener(
                                                                move |this, _ev, _w, cx| {
                                                                    cx.stop_propagation();
                                                                    this.set_notification_mode(
                                                                        mode, cx,
                                                                    );
                                                                },
                                                            ))
                                                            .child(label)
                                                    },
                                                )),
                                        ),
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
                                                .p(px(10.0))
                                                .rounded_sm()
                                                .bg(rgb(STEAM_SUBHEADER))
                                                .border_1()
                                                .border_color(if autostart {
                                                    rgb(STEAM_BLUE)
                                                } else {
                                                    rgb(0x233547)
                                                })
                                                .hover(|s| s.border_color(rgb(STEAM_BLUE)))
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
                                        ),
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
                                .child(
                                    div()
                                        .id("btn-settings-close")
                                        .h(px(34.0))
                                        .px(px(18.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_sm()
                                        .bg(rgb(STEAM_BLUE_BTN))
                                        .hover(|s| s.bg(rgb(STEAM_BLUE_BTN_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(STEAM_TEXT))
                                        .on_click(cx.listener(Self::on_close_settings_modal))
                                        .child(btn_close),
                                ),
                        )
                        .with_animation(
                            "settings-modal-enter",
                            Animation::new(Duration::from_millis(160)),
                            |el, delta| el.opacity(delta),
                        ),
                )
                .with_animation(
                    "settings-backdrop-enter",
                    Animation::new(Duration::from_millis(140)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .with_priority(10)
    }

    /// Reformulated Steam Account Sync Modal with clear step-by-step tutorial
    /// explaining how to find SteamID64 in Steam → Account Details.
    fn render_steam_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let is_focused = self.steam_input.focus.is_focused(window);
        let is_empty = self.steam_input.value.is_empty();
        let has_linked = !self.state.steam_id.is_empty();

        let (
            title,
            connected_badge,
            field_label,
            placeholder,
            tut_title,
            step1,
            step2,
            step3,
            open_acc_lbl,
            tip,
            btn_paste,
            btn_unlink,
            btn_cancel,
            btn_confirm,
        ) = match lang {
            AppLanguage::PtBr => (
                "SINCRONIZAR CONTA STEAM",
                "● CONECTADO",
                "STEAMID64 (17 DÍGITOS)",
                "Ex: 76561198000000000",
                "COMO ENCONTRAR SEU STEAMID64",
                "Abra a Steam, clique no seu nome no canto superior direito e acesse \"Detalhes da conta\".",
                "Logo abaixo do seu nome de usuário, copie o número de 17 dígitos em \"ID Steam\".",
                "Certifique-se de que \"Detalhes de jogos\" esteja como Público em Editar perfil → Privacidade.",
                "Abrir Detalhes da conta na Steam ↗",
                "Jogos adicionados manualmente permanecem separados e nunca são removidos pela sincronização.",
                "Colar",
                "Desvincular conta",
                "Cancelar",
                "Sincronizar",
            ),
            AppLanguage::EsEs => (
                "SINCRONIZAR CUENTA STEAM",
                "● CONECTADO",
                "STEAMID64 (17 DÍGITOS)",
                "Ej: 76561198000000000",
                "CÓMO ENCONTRAR TU STEAMID64",
                "Abre Steam, haz clic en tu nombre arriba a la derecha y entra en \"Detalles de la cuenta\".",
                "Debajo de tu nombre de usuario, copia el número de 17 dígitos en \"ID de Steam\".",
                "Asegúrate de que \"Detalles de juegos\" esté en Público en Editar perfil → Privacidad.",
                "Abrir Detalles de la cuenta en Steam ↗",
                "Los juegos añadidos manualmente se mantienen independientes y nunca se eliminan al sincronizar.",
                "Pegar",
                "Desvincular",
                "Cancelar",
                "Sincronizar",
            ),
            AppLanguage::JaJp => (
                "STEAMアカウント同期",
                "● 接続済み",
                "STEAMID64（17桁）",
                "例: 76561198000000000",
                "STEAMID64の確認方法",
                "Steamを開き、右上のユーザー名をクリックして「アカウント詳細」を開きます。",
                "ユーザー名の下に表示される17桁の「Steam ID」をコピーしてください。",
                "プロフィール編集 → プライバシー設定で「ゲームの詳細」が「公開」になっていることを確認してください。",
                "Steamアカウント詳細を開く ↗",
                "手動で追加したゲームは同期によって削除されません。",
                "貼り付け",
                "連携解除",
                "キャンセル",
                "同期する",
            ),
            _ => (
                "SYNC STEAM ACCOUNT",
                "● CONNECTED",
                "STEAMID64 (17 DIGITS)",
                "e.g. 76561198000000000",
                "HOW TO FIND YOUR STEAMID64",
                "Open Steam, click your username in the top-right corner, and go to \"Account details\".",
                "Right under your username, copy the 17-digit number labeled \"Steam ID\".",
                "Make sure \"Game details\" is set to Public under Edit Profile → Privacy Settings.",
                "Open Steam Account Details ↗",
                "Manually added games stay completely separate and are never removed by account sync.",
                "Paste",
                "Unlink account",
                "Cancel",
                "Sync Account",
            ),
        };

        let steps = [("1", step1), ("2", step2), ("3", step3)];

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
                        .w(px(530.0))
                        .rounded_sm()
                        .bg(rgb(STEAM_BG))
                        .border_1()
                        .border_color(rgb(STEAM_BORDER))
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
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_TEXT))
                                                .child(title),
                                        )
                                        .when(has_linked, |el| {
                                            el.child(
                                                div()
                                                    .px(px(7.0))
                                                    .py(px(2.0))
                                                    .rounded_sm()
                                                    .bg(rgb(STEAM_SALE_BADGE_BG))
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(STEAM_SALE_LIME))
                                                    .child(connected_badge),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .id("btn-close-steam-modal")
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_sm()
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
                        // Body
                        .child(
                            div()
                                .p(px(20.0))
                                .flex()
                                .flex_col()
                                .gap(px(16.0))
                                // Input group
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
                                                .rounded_sm()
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
                                                    cx.listener(Self::on_steam_input_key_down),
                                                )
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, ev, window, cx| {
                                                        cx.stop_propagation();
                                                        window.focus(&this.steam_input.focus);
                                                        this.steam_input.handle_mouse_down(ev);
                                                        cx.notify();
                                                    }),
                                                )
                                                .on_mouse_move(cx.listener(|this, ev, _w, cx| {
                                                    if this.steam_input.handle_mouse_move(ev) {
                                                        cx.notify();
                                                    }
                                                }))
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
                                                    self.steam_input
                                                        .render_canvas(placeholder, is_focused),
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
                                                            .rounded_sm()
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
                                                                    this.steam_input.clear();
                                                                    window.focus(
                                                                        &this.steam_input.focus,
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
                                                        .rounded_sm()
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
                                // Step-by-step Tutorial Card
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .p(px(14.0))
                                        .rounded_sm()
                                        .bg(rgb(STEAM_SUBHEADER))
                                        .border_1()
                                        .border_color(rgb(0x233547))
                                        .flex()
                                        .flex_col()
                                        .gap(px(10.0))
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
                                            div()
                                                .pt(px(2.0))
                                                .child(
                                                    div()
                                                        .id("link-steam-account-details")
                                                        .cursor_pointer()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(rgb(STEAM_BLUE))
                                                        .hover(|s| s.text_color(rgb(STEAM_TEXT)))
                                                        .on_click(|_ev, _w, cx| {
                                                            cx.stop_propagation();
                                                            cx.open_url("https://store.steampowered.com/account/");
                                                        })
                                                        .child(open_acc_lbl),
                                                ),
                                        ),
                                )
                                // Independence note
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                        .child(tip),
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
                                .justify_between()
                                .gap(px(10.0))
                                .child(if has_linked {
                                    div()
                                        .id("btn-unlink-steam")
                                        .h(px(34.0))
                                        .px(px(12.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_sm()
                                        .bg(rgb(STEAM_DANGER_BG))
                                        .hover(|s| s.bg(rgb(STEAM_DANGER_HOVER)))
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xffb4b4))
                                        .on_click(cx.listener(Self::on_unlink_steam_account))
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
                                        .child(
                                            div()
                                                .id("btn-steam-modal-cancel")
                                                .h(px(34.0))
                                                .px(px(16.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_sm()
                                                .bg(rgb(STEAM_BTN_SEC))
                                                .hover(|s| {
                                                    s.bg(rgb(STEAM_BTN_SEC_HOVER))
                                                        .text_color(rgb(STEAM_TEXT))
                                                })
                                                .cursor_pointer()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(STEAM_TEXT_SEC))
                                                .on_click(cx.listener(Self::on_close_steam_modal))
                                                .child(btn_cancel),
                                        )
                                        .child(
                                            div()
                                                .id("btn-steam-modal-confirm")
                                                .h(px(34.0))
                                                .px(px(18.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_sm()
                                                .bg(rgb(STEAM_BLUE_BTN))
                                                .hover(|s| s.bg(rgb(STEAM_BLUE_BTN_HOVER)))
                                                .cursor_pointer()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(STEAM_TEXT))
                                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                                    this.start_steam_account_sync(cx);
                                                }))
                                                .child(btn_confirm),
                                        ),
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
                        .rounded_sm()
                        .bg(rgb(STEAM_BG))
                        .border_1()
                        .border_color(rgb(STEAM_BORDER))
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
                                        .rounded_sm()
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
                                        .rounded_sm()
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
                                        .rounded_sm()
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
                        .rounded_sm()
                        .bg(rgb(STEAM_BG))
                        .border_1()
                        .border_color(rgb(STEAM_BORDER))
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
                                        .rounded_sm()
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
                                        .rounded_sm()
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
                                        .rounded_sm()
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
            .rounded_sm()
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
        let appid = game.appid;
        let on_sale = game.price.is_on_sale();
        let usd_rate = self.state.usd_to_brl;
        let is_best_ever = game.price.is_at_historical_low(usd_rate);
        let is_fav = game.is_favorite;
        let is_off_wishlist =
            !self.state.steam_id.is_empty() && game.source == GameSource::Manual;

        let card_bg = if is_best_ever {
            rgb(0x13293d)
        } else {
            rgb(STEAM_CARD_BG)
        };
        let card_hover_bg = if is_best_ever {
            rgb(0x18344d)
        } else {
            rgb(STEAM_CARD_HOVER)
        };
        let border_color = if is_best_ever {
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
                .rounded_sm()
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
                .rounded_sm()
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

        let base_price = game.price.display_base_price(lang);
        let current_price = game.price.display_current_price(lang);
        let historical_low = game
            .price
            .display_historical_low(lang, usd_rate)
            .map(|s| s.to_uppercase());

        let (record_lbl, best_ribbon_lbl, off_wishlist_lbl) = match lang {
            AppLanguage::PtBr => ("RECORDE", "★ MELHOR PREÇO", "FORA DA WISHLIST"),
            AppLanguage::EsEs => ("RÉCORD", "★ MEJOR PRECIO", "FUERA DE WISHLIST"),
            AppLanguage::JaJp => ("最安値記録", "★ 最安値", "リスト外"),
            _ => ("ALL-TIME LOW", "★ BEST PRICE", "NOT ON WISHLIST"),
        };

        let steam_price_widget = if on_sale {
            div()
                .flex()
                .flex_row()
                .rounded_sm()
                .overflow_hidden()
                .flex_shrink_0()
                .child(
                    div()
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(rgb(STEAM_SALE_BADGE_BG))
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(STEAM_SALE_LIME))
                        .child(format!("-{}%", game.price.discount_percent)),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .bg(rgb(STEAM_PRICE_BOX))
                        .flex()
                        .flex_col()
                        .items_end()
                        .justify_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(STEAM_PRICE_STRIKE))
                                .line_through()
                                .child(base_price),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(STEAM_SALE_LIME))
                                .child(current_price),
                        ),
                )
        } else {
            // Match the exact sharp corners, padding, and height of the on-sale price box
            div()
                .h(px(34.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(STEAM_PRICE_BOX))
                .flex_shrink_0()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(STEAM_PRICE_NORMAL))
                .child(current_price)
        };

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
            .rounded_sm()
            .bg(card_bg)
            .border_1()
            .when(is_best_ever, |el| el.border_l(px(3.0)))
            .border_color(border_color)
            .hover(move |s| {
                s.bg(card_hover_bg).border_color(if is_best_ever {
                    rgb(STEAM_BLUE)
                } else if on_sale {
                    rgb(STEAM_SALE_LIME)
                } else {
                    rgb(STEAM_BLUE)
                })
            })
            .cursor_pointer()
            .on_click(cx.listener(move |_this, _ev, _w, cx| {
                let url = format!("https://store.steampowered.com/app/{}/", appid);
                cx.open_url(&url);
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
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(STEAM_TEXT))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .child(game.display_name()),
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
                                                        "fav-game-{}",
                                                        appid
                                                    )))
                                                    .w(px(22.0))
                                                    .h(px(22.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded_sm()
                                                    .bg(if is_fav {
                                                        rgba(0xf5c51822)
                                                    } else {
                                                        rgba(0x0b101766)
                                                    })
                                                    .border_1()
                                                    .border_color(if is_fav {
                                                        rgba(0xf5c51877)
                                                    } else {
                                                        rgba(0xffffff14)
                                                    })
                                                    .text_xs()
                                                    .text_color(if is_fav {
                                                        rgb(STEAM_STAR_GOLD)
                                                    } else {
                                                        rgb(STEAM_TEXT_MUTED)
                                                    })
                                                    .hover(|s| {
                                                        s.bg(rgba(0xf5c51833))
                                                            .border_color(rgb(STEAM_STAR_GOLD))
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
                                                    .w(px(22.0))
                                                    .h(px(22.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded_sm()
                                                    .bg(rgba(0x0b101766))
                                                    .border_1()
                                                    .border_color(rgba(0xffffff14))
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(STEAM_TEXT_MUTED))
                                                    .hover(|s| {
                                                        s.bg(rgb(STEAM_DANGER_BG))
                                                            .border_color(rgb(STEAM_DANGER_BORDER))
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
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .when_some(historical_low, |el, hist| {
                                        el.child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(1.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(STEAM_TEXT_MUTED))
                                                        .child(record_lbl),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(if is_best_ever {
                                                            rgb(STEAM_BLUE)
                                                        } else {
                                                            rgb(STEAM_TEXT_SEC)
                                                        })
                                                        .overflow_hidden()
                                                        .text_ellipsis()
                                                        .whitespace_nowrap()
                                                        .child(hist),
                                                ),
                                        )
                                    }),
                            )
                            .child(steam_price_widget),
                    ),
            )
            // Top-left corner tags painted LAST (on top of cover):
            // - If Best Price only: `★ MELHOR PREÇO` at (-1, -1)
            // - If Off Wishlist only: subtle `FORA DA WISHLIST` at (-1, -1)
            // - If Both: `★ MELHOR PREÇO` first, then `FORA DA WISHLIST` right beside it with spacing
            .when(is_best_ever || is_off_wishlist, |el| {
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
                                    .rounded_br_md()
                                    .bg(rgb(STEAM_BLUE_BTN))
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(STEAM_TEXT))
                                    .child(best_ribbon_lbl),
                            )
                        })
                        .when(is_off_wishlist, |row| {
                            row.child(
                                div()
                                    .px(px(7.0))
                                    .py(px(2.0))
                                    .when(!is_best_ever, |tag| tag.rounded_br_md())
                                    .when(is_best_ever, |tag| tag.rounded_b_md())
                                    .bg(rgba(0x16202de6))
                                    .border_r_1()
                                    .border_b_1()
                                    .when(is_best_ever, |tag| tag.border_l_1())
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
}

impl Render for WishlistApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let viewport_width = f32::from(window.viewport_size().width);
        let columns: usize = if viewport_width >= 960.0 { 2 } else { 1 };
        let usd_rate = self.state.usd_to_brl;

        let search_query = self.list_filter_input.value.trim().to_lowercase();

        let mut filtered_games: Vec<WishlistGame> = self
            .state
            .games
            .iter()
            .filter(|g| match self.filter {
                FilterMode::All => true,
                FilterMode::Favorites => g.is_favorite,
                FilterMode::OnSaleOnly => g.price.is_on_sale(),
                FilterMode::HistoricalLow => g.price.is_at_historical_low(usd_rate),
                FilterMode::DeepDiscount50 => g.price.discount_percent >= 50,
                FilterMode::ManualOnly => g.source == GameSource::Manual,
                FilterMode::FreeOnly => g.price.is_free,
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
                    let ba = a.price.is_at_historical_low(usd_rate);
                    let bb = b.price.is_at_historical_low(usd_rate);
                    bb.cmp(&ba)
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
            .child(self.render_header(window, cx))
            .child(
                div()
                    .id("wishlist-scroll-area")
                    .flex_1()
                    .w_full()
                    .overflow_y_scroll()
                    .p(px(18.0))
                    .child(body_content),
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
            .when(self.show_settings_modal, |el| {
                el.child(self.render_settings_modal(window, cx))
            })
            .when(self.show_clear_modal, |el| {
                el.child(self.render_clear_modal(cx))
            })
            .when(self.pending_remove_game.is_some(), |el| {
                el.child(self.render_remove_synced_modal(cx))
            })
    }
}
