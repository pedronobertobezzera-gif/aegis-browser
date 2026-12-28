use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gdk::prelude::*;
use gtk::prelude::*;
use javascriptcore::ValueExt;
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};
use uuid::Uuid;
use webkit2gtk::{
    FindOptions, GeolocationPermissionRequest, LoadEvent, NavigationPolicyDecision,
    NavigationPolicyDecisionExt, NotificationPermissionRequest, PermissionRequestExt,
    PolicyDecisionExt, PolicyDecisionType, PrintOperation, PrintOperationExt,
    ResponsePolicyDecision, ResponsePolicyDecisionExt, SettingsExt, SnapshotOptions,
    SnapshotRegion, URIRequestExt, URIResponseExt, UserContentInjectedFrames, UserContentManager,
    UserContentManagerExt, UserMediaPermissionRequest, UserScript, UserScriptInjectionTime,
    WebContext, WebContextExt, WebInspectorExt, WebView, WebViewExt, WebViewExtManual,
    WebsiteDataManagerExtManual, WebsiteDataTypes, FindControllerExt,
};

use crate::adblock::{extract_domain, extract_youtube_video_id, AdBlockEngine};
use crate::downloader::DownloadManager;
use crate::importer::{detect_installed_browsers, import_from_browser, parse_html_bookmarks, ImportSummary};
use crate::protocol::{
    AdblockState, BackendEvent, DownloadItem, TabInfo, UiCommand, UpdateStatus,
};
use crate::security::{self, RiskLevel, SecurityMonitor};
use crate::storage::Storage;
use crate::updater;
use crate::url_utils::{build_ui_html, linux_user_agent, resolve_omnibox_input, strip_tracking_params};

const LOGO_PNG_BYTES: &[u8] = include_bytes!("../assets/aegis_logo.png");

enum AppEvent {
    UiMessage(String),
    TabContentMessage { tab_id: String, message: String },
    DownloadsChanged(Vec<DownloadItem>),
    AdblockListsUpdated(Result<usize, String>),
    SponsorBlockReady { tab_id: String, video_id: String, segments: Vec<(f64, f64)> },
    TranslationReady { tab_id: String, target_lang: String, result: Result<Vec<(usize, String)>, String> },
    UpdateChecked(UpdateStatus),
    UpdateStaged(Result<String, String>),
    BrowsingDataCleared(bool),
    TickAutoSuspend,
}

struct LinuxTab {
    info: TabInfo,
    webview: Option<WebView>,
    last_active: Instant,
    pending_url: Option<String>,
    ipc_nonce: String,
}

struct LinuxBrowserApp {
    window: gtk::Window,
    overlay: gtk::Overlay,
    ui_webview: WebView,
    ui_ready: bool,

    width: i32,
    height: i32,
    top_offset: i32,
    left_offset: i32,
    sidebar_open: bool,
    overlay_open: bool,
    fullscreen: bool,

    tabs: Vec<LinuxTab>,
    active_tab_id: String,
    split_tab_id: Option<String>,
    active_workspace_id: String,
    closed_tabs: Vec<(String, bool)>,
    bypassed_domains: Arc<parking_lot::RwLock<HashSet<String>>>,
    startup_urls: Vec<String>,
    is_secondary_window: bool,
    sponsorblock_cache: HashMap<String, Vec<(f64, f64)>>,
    update_status: UpdateStatus,
    pending_translate_tab: Option<(String, Instant)>,

    storage: Arc<Storage>,
    adblock: Arc<AdBlockEngine>,
    downloader: Arc<DownloadManager>,
    security: Arc<SecurityMonitor>,
    tx: UnboundedSender<AppEvent>,
    rt_handle: tokio::runtime::Handle,
}

pub fn run() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("Falha ao criar runtime Tokio");

    gtk::init().expect("Falha ao inicializar GTK3 (verifique DISPLAY / WAYLAND_DISPLAY)");

    let storage = Arc::new(Storage::load());
    let snap = storage.snapshot();

    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let is_secondary_window = raw_args.iter().any(|a| a == "--new-window");
    let cli_url = raw_args.into_iter().find(|a| {
        a != "--new-window"
            && !security::is_dangerous_scheme(a)
            && (a.starts_with("http://") || a.starts_with("https://") || a.contains('.'))
    });

    let adblock = Arc::new(AdBlockEngine::new(
        storage.data_dir.clone(),
        snap.adblock_total,
        snap.adblock_bytes_saved,
        snap.adblock_time_saved_ms,
        snap.adblock_allowed_sites.clone(),
        snap.adblock_custom_domains.clone(),
        snap.settings.cosmetic_filtering,
    ));

    let (tx, mut rx) = unbounded_channel::<AppEvent>();

    let dl_tx = tx.clone();
    let downloader = DownloadManager::with_initial_history(
        rt.handle().clone(),
        snap.downloads_history.clone(),
        Arc::new(move |list| {
            let _ = dl_tx.send(AppEvent::DownloadsChanged(list));
        }),
    );

    if let Some(gtk_settings) = gtk::Settings::default() {
        gtk_settings.set_gtk_application_prefer_dark_theme(snap.settings.theme != "light");
    }

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Aegis Browser");
    window.set_default_size(1340, 840);
    window.set_size_request(760, 520);
    apply_window_icon(&window);

    // WebView privilegiado da interface do Aegis (base do gtk::Overlay)
    let ui_ucm = UserContentManager::new();
    ui_ucm.register_script_message_handler("aegis");
    {
        let tx_ui = tx.clone();
        ui_ucm.connect_script_message_received(Some("aegis"), move |_, js_result| {
            if let Some(val) = js_result.js_value() {
                let text = val.to_str().to_string();
                let _ = tx_ui.send(AppEvent::UiMessage(text));
            }
        });
    }

    let ui_ctx = WebContext::default().expect("Falha ao criar WebContext GTK");
    let ui_webview = WebView::new_with_context_and_user_content_manager(&ui_ctx, &ui_ucm);
    if let Some(s) = WebViewExt::settings(&ui_webview) {
        s.set_enable_developer_extras(cfg!(debug_assertions));
        s.set_enable_javascript(true);
    }
    ui_webview.load_html(&build_ui_html(), Some("https://aegis.local/"));

    let overlay = gtk::Overlay::new();
    overlay.add(&ui_webview);
    window.add(&overlay);

    let mut startup_urls = Vec::new();
    if let Some(u) = cli_url {
        if !u.trim().is_empty() {
            startup_urls.push(u);
        }
    }
    if !is_secondary_window && snap.settings.restore_session && snap.onboarding_done {
        for u in snap.session_urls {
            if (u.starts_with("http://") || u.starts_with("https://")) && !startup_urls.contains(&u)
            {
                startup_urls.push(u);
            }
        }
    }

    let first_id = Uuid::new_v4().to_string();
    let first_tab = LinuxTab {
        info: TabInfo {
            id: first_id.clone(),
            workspace_id: "default".to_string(),
            title: "Nova aba".to_string(),
            url: "aegis://newtab".to_string(),
            favicon: String::new(),
            is_loading: false,
            can_go_back: false,
            can_go_forward: false,
            is_incognito: false,
            is_pinned: false,
            is_suspended: false,
            is_internal: true,
            blocked_count: 0,
            is_secure: true,
            zoom: 1.0,
            is_audible: false,
            is_muted: false,
            volume: 100,
        },
        webview: None,
        last_active: Instant::now(),
        pending_url: None,
        ipc_nonce: Uuid::new_v4().simple().to_string(),
    };

    let show_bm = snap.settings.show_bookmarks_bar;
    let vertical = snap.settings.vertical_tabs;
    let top_offset = match (vertical, show_bm) {
        (true, true) => 76,
        (true, false) => 44,
        (false, true) => 116,
        (false, false) => 84,
    };
    let left_offset = if vertical { 240 } else { 0 };

    let sec = Arc::new(SecurityMonitor::new(&storage.data_dir));
    // Verificação 1-shot assíncrona de integridade SHA-256 do binário ELF
    {
        let sec_hash = sec.clone();
        rt.spawn(async move {
            if let Ok(exe) = std::env::current_exe() {
                if let Ok(hash) = security::sha256_file(&exe) {
                    sec_hash.record(
                        RiskLevel::Low,
                        "integrity",
                        &format!("SHA-256 ELF verificado: {}...", &hash[..16]),
                    );
                }
            }
        });
    }

    let app = Rc::new(RefCell::new(LinuxBrowserApp {
        window: window.clone(),
        overlay: overlay.clone(),
        ui_webview: ui_webview.clone(),
        ui_ready: false,
        width: 1340,
        height: 840,
        top_offset,
        left_offset,
        sidebar_open: false,
        overlay_open: false,
        fullscreen: false,
        tabs: vec![first_tab],
        active_tab_id: first_id,
        split_tab_id: None,
        active_workspace_id: "default".to_string(),
        closed_tabs: Vec::new(),
        bypassed_domains: Arc::new(parking_lot::RwLock::new(HashSet::new())),
        startup_urls,
        is_secondary_window,
        sponsorblock_cache: HashMap::new(),
        update_status: UpdateStatus::default(),
        pending_translate_tab: None,
        storage,
        adblock,
        downloader,
        security: sec,
        tx: tx.clone(),
        rt_handle: rt.handle().clone(),
    }));

    // Redimensionamento contínuo (Wayland & X11)
    {
        let app_rsz = app.clone();
        window.connect_size_allocate(move |_, alloc| {
            let mut a = app_rsz.borrow_mut();
            let w = alloc.width();
            let h = alloc.height();
            if w != a.width || h != a.height {
                a.width = w;
                a.height = h;
                a.relayout();
            }
        });
    }

    {
        let app_close = app.clone();
        window.connect_delete_event(move |_, _| {
            app_close.borrow().save_session();
            gtk::main_quit();
            gtk::glib::Propagation::Proceed
        });
    }

    // Checagem silenciosa de atualizações na inicialização
    app.borrow().schedule_startup_update_check();

    // Economia automática de memória (a cada 15s)
    {
        let tx_tick = tx.clone();
        rt.spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(15));
            loop {
                interval.tick().await;
                if tx_tick.send(AppEvent::TickAutoSuspend).is_err() {
                    break;
                }
            }
        });
    }

    // Loop de eventos assíncrono na thread principal do GTK (0% CPU em repouso)
    let app_loop = app.clone();
    gtk::glib::MainContext::default().spawn_local(async move {
        while let Some(ev) = rx.recv().await {
            match ev {
                AppEvent::UiMessage(raw) => {
                    handle_ui_message(&app_loop, &raw);
                }
                AppEvent::TabContentMessage { tab_id, message } => {
                    app_loop.borrow_mut().on_tab_content_message(&tab_id, message);
                }
                AppEvent::DownloadsChanged(downloads) => {
                    let a = app_loop.borrow();
                    a.storage.save_downloads_history(downloads.clone());
                    a.emit(&BackendEvent::DownloadsUpdated { downloads });
                }
                AppEvent::AdblockListsUpdated(res) => {
                    let a = app_loop.borrow();
                    match res {
                        Ok(n) => {
                            a.emit(&BackendEvent::AdblockUpdated {
                                adblock: a.build_adblock_state(),
                            });
                            a.toast("success", format!("Listas atualizadas ({n} domínios bloqueados)"));
                        }
                        Err(e) => a.toast("error", e),
                    }
                }
                AppEvent::SponsorBlockReady { tab_id, video_id, segments } => {
                    let mut a = app_loop.borrow_mut();
                    a.sponsorblock_cache.insert(video_id.clone(), segments.clone());
                    if !segments.is_empty() {
                        if let Some(nonce) = a.tab_ipc_nonce(&tab_id) {
                            let js = AdBlockEngine::sponsorblock_script(&video_id, &segments, &nonce);
                            a.run_script_on_tab(&tab_id, &js);
                        }
                    }
                }
                AppEvent::TranslationReady { tab_id, target_lang, result } => {
                    let a = app_loop.borrow();
                    match result {
                        Ok(pairs) if !pairs.is_empty() => {
                            let js = AdBlockEngine::translate_apply_script(&pairs);
                            a.run_script_on_tab(&tab_id, &js);
                            a.toast("success", format!("Página traduzida ({target_lang})"));
                        }
                        Ok(_) => a.toast("info", "Nenhum texto traduzível encontrado"),
                        Err(e) => a.toast("error", e),
                    }
                }
                AppEvent::UpdateChecked(status) => {
                    let mut a = app_loop.borrow_mut();
                    let avail = status.update_available;
                    let latest = status.latest_version.clone();
                    a.update_status = status.clone();
                    a.emit(&BackendEvent::UpdateStatusChanged { status });
                    if avail {
                        if let Some(v) = latest {
                            a.toast("info", format!("Nova versão v{v} disponível em Configurações"));
                        }
                    }
                }
                AppEvent::UpdateStaged(res) => {
                    let mut a = app_loop.borrow_mut();
                    a.update_status.downloading = false;
                    let status = a.update_status.clone();
                    a.emit(&BackendEvent::UpdateStatusChanged { status });
                    match res {
                        Ok(msg) => a.toast("success", msg),
                        Err(e) => a.toast("error", e),
                    }
                }
                AppEvent::BrowsingDataCleared(ok) => {
                    let a = app_loop.borrow();
                    if ok {
                        a.toast("success", "Dados de navegação limpos");
                    } else {
                        a.toast("error", "Não foi possível limpar todos os dados");
                    }
                }
                AppEvent::TickAutoSuspend => {
                    app_loop.borrow_mut().auto_suspend_idle_tabs();
                }
            }
        }
    });

    window.show_all();
    gtk::main();
}

impl LinuxBrowserApp {
    fn emit(&self, ev: &BackendEvent) {
        if !self.ui_ready {
            return;
        }
        if let Ok(json) = serde_json::to_string(ev) {
            let script = format!("window.__aegisReceive && window.__aegisReceive({json});");
            self.ui_webview
                .run_javascript(&script, None::<&gio::Cancellable>, |_| {});
        }
    }

    fn toast(&self, kind: &str, message: impl Into<String>) {
        self.emit(&BackendEvent::Toast {
            kind: kind.to_string(),
            message: message.into(),
        });
    }

    fn tab_ipc_nonce(&self, tab_id: &str) -> Option<String> {
        self.tabs
            .iter()
            .find(|t| t.info.id == tab_id)
            .map(|t| t.ipc_nonce.clone())
    }

    fn run_script_on_tab(&self, tab_id: &str, js: &str) {
        if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
            if let Some(ref wv) = tab.webview {
                wv.run_javascript(js, None::<&gio::Cancellable>, |_| {});
            }
        }
    }

    fn build_adblock_state(&self) -> AdblockState {
        let cur = self.tabs.iter().find(|t| t.info.id == self.active_tab_id);
        let dom = cur
            .filter(|t| !t.info.is_internal)
            .map(|t| extract_domain(&t.info.url))
            .unwrap_or_default();
        let allowed = !dom.is_empty() && self.adblock.is_site_allowed(&dom);
        let tab_blocked = self.adblock.tab_blocked_count(&self.active_tab_id);
        AdblockState {
            enabled: self.adblock.is_enabled(),
            stats: self.adblock.stats(),
            allowed_sites: self.adblock.allowed_sites_list(),
            custom_domains: self.adblock.custom_domains_list(),
            current_domain: dom,
            current_site_allowed: allowed,
            current_tab_blocked: tab_blocked,
        }
    }

    fn emit_tabs(&self) {
        let snap = self.storage.snapshot();
        let tabs: Vec<TabInfo> = self.tabs.iter().map(|t| t.info.clone()).collect();
        self.emit(&BackendEvent::TabsUpdated {
            tabs,
            active_tab_id: self.active_tab_id.clone(),
            split_tab_id: self.split_tab_id.clone(),
            workspaces: snap.workspaces,
            active_workspace_id: self.active_workspace_id.clone(),
            adblock: self.build_adblock_state(),
        });
    }

    fn emit_full_state(&self) {
        let snap = self.storage.snapshot();
        let tabs: Vec<TabInfo> = self.tabs.iter().map(|t| t.info.clone()).collect();
        self.emit(&BackendEvent::FullState {
            tabs,
            active_tab_id: self.active_tab_id.clone(),
            split_tab_id: self.split_tab_id.clone(),
            workspaces: snap.workspaces,
            active_workspace_id: self.active_workspace_id.clone(),
            adblock: self.build_adblock_state(),
            downloads: self.downloader.list(),
            history: snap.history,
            bookmarks: snap.bookmarks,
            top_sites: snap.top_sites,
            settings: snap.settings,
            notes: snap.notes,
            dark_sites: snap.dark_sites,
            site_permissions: snap.site_permissions,
            passwords: self.storage.list_passwords(),
            update_status: self.update_status.clone(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            fullscreen: self.fullscreen,
            onboarding_done: snap.onboarding_done,
            detected_browsers: detect_installed_browsers(),
        });
    }

    fn save_session(&self) {
        if self.is_secondary_window {
            return;
        }
        let urls: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| !t.info.is_incognito && !t.info.is_internal)
            .map(|t| t.info.url.clone())
            .take(25)
            .collect();
        self.storage.save_session_urls(urls);
    }

    fn sync_adblock_storage(&self) {
        let allowed = self.adblock.allowed_sites_list();
        let custom = self.adblock.custom_domains_list();
        let stats = self.adblock.stats();
        self.storage.sync_adblock(
            stats.total_blocked,
            stats.bytes_saved_est,
            stats.time_saved_ms_est,
            allowed,
            custom,
        );
    }

    fn relayout(&self) {
        let top = if self.fullscreen { 0 } else { self.top_offset.max(40) };
        let left = if self.fullscreen { 0 } else { self.left_offset.max(0) };
        let right = if self.sidebar_open && !self.fullscreen { 360 } else { 0 };
        let avail_w = (self.width - left - right).max(0);
        let avail_h = (self.height - top).max(0);

        let show_web = !self.overlay_open && avail_w > 40 && avail_h > 40;
        let active_is_web = self
            .tabs
            .iter()
            .find(|t| t.info.id == self.active_tab_id)
            .map(|t| !t.info.is_internal && t.webview.is_some())
            .unwrap_or(false);
        let split_is_web = self
            .split_tab_id
            .as_ref()
            .and_then(|sid| self.tabs.iter().find(|t| t.info.id == *sid))
            .map(|t| !t.info.is_internal && t.webview.is_some())
            .unwrap_or(false);

        let split_active = show_web && active_is_web && split_is_web;

        for tab in &self.tabs {
            let Some(ref wv) = tab.webview else {
                continue;
            };
            if !show_web || tab.info.is_internal {
                wv.hide();
                continue;
            }
            if tab.info.id == self.active_tab_id {
                let w = if split_active { (avail_w / 2).max(1) } else { avail_w };
                wv.set_halign(gtk::Align::Start);
                wv.set_valign(gtk::Align::Start);
                wv.set_margin_start(left);
                wv.set_margin_top(top);
                wv.set_size_request(w, avail_h);
                wv.show();
            } else if split_active && self.split_tab_id.as_deref() == Some(tab.info.id.as_str()) {
                let left_w = (avail_w / 2).max(1);
                let right_w = (avail_w - left_w - 1).max(1);
                wv.set_halign(gtk::Align::Start);
                wv.set_valign(gtk::Align::Start);
                wv.set_margin_start(left + left_w + 1);
                wv.set_margin_top(top);
                wv.set_size_request(right_w, avail_h);
                wv.show();
            } else {
                wv.hide();
            }
        }
    }

    fn set_fullscreen(&mut self, fs: bool) {
        self.fullscreen = fs;
        if fs {
            self.window.fullscreen();
        } else {
            self.window.unfullscreen();
        }
        self.emit(&BackendEvent::FullscreenChanged { fullscreen: fs });
        self.relayout();
    }

    fn show_error_page(&mut self, tab_id: &str, failed_url: &str, code: &str, reason: &str) {
        let enc_url: String =
            url::form_urlencoded::byte_serialize(failed_url.as_bytes()).collect();
        let enc_code: String = url::form_urlencoded::byte_serialize(code.as_bytes()).collect();
        let enc_reason: String =
            url::form_urlencoded::byte_serialize(reason.as_bytes()).collect();
        let internal_url =
            format!("aegis://error?url={enc_url}&code={enc_code}&reason={enc_reason}");
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.url = internal_url;
            tab.info.is_internal = true;
            tab.info.is_loading = false;
            tab.info.is_secure = true;
            tab.info.title = "Não foi possível conectar".to_string();
        }
        self.relayout();
        self.emit_tabs();
    }

    fn show_blocked_page(&mut self, tab_id: &str, blocked_url: &str, reason: &str) {
        let enc_url: String =
            url::form_urlencoded::byte_serialize(blocked_url.as_bytes()).collect();
        let enc_reason: String =
            url::form_urlencoded::byte_serialize(reason.as_bytes()).collect();
        let internal_url = format!("aegis://blocked?url={enc_url}&reason={enc_reason}");
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.url = internal_url;
            tab.info.is_internal = true;
            tab.info.is_loading = false;
            tab.info.is_secure = true;
            tab.info.title = "Site bloqueado".to_string();
        }
        self.relayout();
        self.emit_tabs();
    }

    fn assess_download_risk(&self, url: &str, suggested_name: Option<&str>) -> Option<String> {
        let dom = extract_domain(url);
        if !dom.is_empty() && self.adblock.should_block_host(&dom) && !self.adblock.is_site_allowed(&dom) {
            return Some(format!(
                "O domínio '{dom}' está listado como suspeito ou malicioso no filtro do Aegis."
            ));
        }
        let fname = suggested_name
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                url::Url::parse(url)
                    .ok()
                    .and_then(|u| u.path_segments()?.last().map(|s| s.to_string()))
                    .unwrap_or_default()
            });
        if security::is_dangerous_download_ext(&fname) {
            return Some(format!(
                "Arquivo executável ou script potencialmente perigoso ({fname}). Só baixe se confiar na origem."
            ));
        }
        if url.starts_with("http://") {
            return Some(
                "Download por conexão HTTP sem criptografia — o arquivo pode ser alterado na rede."
                    .to_string(),
            );
        }
        None
    }

    fn schedule_startup_update_check(&self) {
        let settings = self.storage.snapshot().settings;
        if !settings.auto_check_updates || settings.update_manifest_url.trim().is_empty() {
            return;
        }
        let url = settings.update_manifest_url;
        let tx = self.tx.clone();
        self.rt_handle.spawn(async move {
            tokio::time::sleep(Duration::from_secs(4)).await;
            let st = updater::check_for_updates(&url).await;
            let _ = tx.send(AppEvent::UpdateChecked(st));
        });
    }

    fn suspend_tab(&mut self, tab_id: &str) {
        if tab_id == self.active_tab_id || self.split_tab_id.as_deref() == Some(tab_id) {
            return;
        }
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            if tab.info.is_internal || tab.info.is_audible || tab.info.is_suspended {
                return;
            }
            if let Some(wv) = tab.webview.take() {
                self.overlay.remove(&wv);
            }
            tab.pending_url = Some(tab.info.url.clone());
            tab.info.is_suspended = true;
            tab.info.is_loading = false;
        }
        self.emit_tabs();
    }

    fn auto_suspend_idle_tabs(&mut self) {
        let secs = self.storage.snapshot().settings.auto_suspend_secs;
        if secs == 0 {
            return;
        }
        let threshold = Duration::from_secs(secs);
        let to_suspend: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| {
                t.info.id != self.active_tab_id
                    && self.split_tab_id.as_deref() != Some(t.info.id.as_str())
                    && !t.info.is_internal
                    && !t.info.is_pinned
                    && !t.info.is_audible
                    && !t.info.is_suspended
                    && t.webview.is_some()
                    && t.last_active.elapsed() >= threshold
            })
            .map(|t| t.info.id.clone())
            .collect();
        for id in to_suspend {
            self.suspend_tab(&id);
        }
    }

    fn on_tab_content_message(&mut self, tab_id: &str, raw: String) {
        let Some(rest) = raw.strip_prefix("__AEGIS_MSG__:") else {
            return;
        };
        let Some((nonce, body)) = rest.split_once(':') else {
            return;
        };
        let (expected_nonce, tab_url, tab_incog) = match self.tabs.iter().find(|t| t.info.id == tab_id) {
            Some(t) => (t.ipc_nonce.clone(), t.info.url.clone(), t.info.is_incognito),
            None => return,
        };
        if nonce != expected_nonce {
            self.security.record(
                RiskLevel::High,
                "ipc_spoof",
                "Mensagem IPC de conteúdo rejeitada por nonce inválido",
            );
            return;
        }

        if let Some(payload) = body.strip_prefix("TRANSLATE:") {
            let authorized = self
                .pending_translate_tab
                .as_ref()
                .map(|(tid, at)| tid == tab_id && at.elapsed() <= Duration::from_secs(15))
                .unwrap_or(false);
            if !authorized {
                return;
            }
            self.pending_translate_tab = None;
            #[derive(serde::Deserialize)]
            struct TranslatePayload {
                lang: String,
                items: Vec<(usize, String)>,
            }
            if let Ok(mut parsed) = serde_json::from_str::<TranslatePayload>(payload) {
                parsed.items.truncate(180);
                self.toast("info", "Traduzindo página...");
                let tx = self.tx.clone();
                let tid = tab_id.to_string();
                let lang = parsed.lang.clone();
                self.rt_handle.spawn(async move {
                    let res = updater::translate_batch_texts(parsed.items, &lang).await;
                    let _ = tx.send(AppEvent::TranslationReady {
                        tab_id: tid,
                        target_lang: lang,
                        result: res,
                    });
                });
            }
        } else if let Some(payload) = body.strip_prefix("CRED:") {
            if tab_incog {
                return;
            }
            if !self
                .security
                .allow_rate(&format!("cred:{tab_id}"), 4, Duration::from_secs(60))
            {
                return;
            }
            #[derive(serde::Deserialize)]
            struct CredPayload {
                username: String,
                password: String,
            }
            if let Ok(c) = serde_json::from_str::<CredPayload>(payload) {
                let dom = extract_domain(&tab_url);
                let user = c.username.trim().to_string();
                if dom.is_empty() || user.is_empty() || c.password.len() < 3 || c.password.len() > 512 {
                    return;
                }
                let existing = self.storage.list_passwords();
                if let Some(found) = existing
                    .iter()
                    .find(|p| p.domain == dom && p.username.eq_ignore_ascii_case(&user))
                {
                    if found.password == c.password {
                        return;
                    }
                    self.emit(&BackendEvent::PasswordPrompt {
                        domain: dom,
                        url: tab_url,
                        username: user,
                        password: c.password,
                        is_update: true,
                    });
                } else {
                    self.emit(&BackendEvent::PasswordPrompt {
                        domain: dom,
                        url: tab_url,
                        username: user,
                        password: c.password,
                        is_update: false,
                    });
                }
            }
        } else if let Some(text) = body.strip_prefix("TOAST:") {
            if !self
                .security
                .allow_rate(&format!("toast:{tab_id}"), 6, Duration::from_secs(10))
            {
                return;
            }
            let clean: String = text.chars().filter(|c| !c.is_control()).take(140).collect();
            if !clean.is_empty() {
                self.toast("info", clean);
            }
        }
    }
}

fn create_tab_webview(app_rc: &Rc<RefCell<LinuxBrowserApp>>, tab_id: &str, initial_url: &str) {
    let (is_incognito, ipc_nonce, cfg, overlay, tx) = {
        let a = app_rc.borrow();
        let Some(tab) = a.tabs.iter().find(|t| t.info.id == tab_id) else {
            return;
        };
        if tab.webview.is_some() {
            return;
        }
        (
            tab.info.is_incognito,
            tab.ipc_nonce.clone(),
            a.storage.snapshot().settings,
            a.overlay.clone(),
            a.tx.clone(),
        )
    };

    let ucm = UserContentManager::new();
    ucm.register_script_message_handler("aegis");
    {
        let tx_msg = tx.clone();
        let tid = tab_id.to_string();
        let app_peek = app_rc.clone();
        ucm.connect_script_message_received(Some("aegis"), move |_, js_result| {
            if let Some(val) = js_result.js_value() {
                let text = val.to_str().to_string();
                // Link Peek (Shift+Click) precisa criar aba diretamente na thread GTK
                if let Some(rest) = text.strip_prefix("__AEGIS_MSG__:") {
                    if let Some((nonce, body)) = rest.split_once(':') {
                        if let Some(peek_url) = body.strip_prefix("PEEK:") {
                            let valid = {
                                let a = app_peek.borrow();
                                a.tab_ipc_nonce(&tid).as_deref() == Some(nonce)
                                    && security::is_safe_web_url(peek_url, false)
                            };
                            if valid {
                                let incog = app_peek
                                    .borrow()
                                    .tabs
                                    .iter()
                                    .find(|t| t.info.id == tid)
                                    .map(|t| t.info.is_incognito)
                                    .unwrap_or(false);
                                let new_id = create_tab(&app_peek, Some(peek_url.to_string()), incog, false);
                                let mut a = app_peek.borrow_mut();
                                a.split_tab_id = Some(new_id);
                                a.relayout();
                                a.emit_tabs();
                                return;
                            }
                        }
                    }
                }
                let _ = tx_msg.send(AppEvent::TabContentMessage {
                    tab_id: tid.clone(),
                    message: text,
                });
            }
        });
    }

    // Injeta script de inicialização (AdBlock cosmético, anti-cookies, Link Peek, detecção de login, Aegis identity)
    let init_js = AdBlockEngine::document_init_script(
        cfg.cosmetic_filtering,
        cfg.block_cookie_banners,
        &ipc_nonce,
    );
    let script = UserScript::new(
        &init_js,
        UserContentInjectedFrames::AllFrames,
        UserScriptInjectionTime::Start,
        &[],
        &[],
    );
    ucm.add_script(&script);

    let ctx = if is_incognito {
        WebContext::new_ephemeral()
    } else {
        WebContext::default().expect("WebContext")
    };

    let wv = WebView::new_with_context_and_user_content_manager(&ctx, &ucm);
    if let Some(s) = WebViewExt::settings(&wv) {
        s.set_user_agent(Some(&linux_user_agent()));
        s.set_enable_javascript(true);
        s.set_enable_developer_extras(true);
        s.set_enable_smooth_scrolling(true);
        s.set_enable_media_stream(true);
    }

    // Título, URL, áudio, navegação e estado de carregamento
    {
        let app_c = app_rc.clone();
        let tid = tab_id.to_string();
        wv.connect_notify_local(Some("title"), move |view, _| {
            if let Some(title) = view.title() {
                let mut a = app_c.borrow_mut();
                if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tid) {
                    if !tab.info.is_internal && !title.is_empty() {
                        tab.info.title = title.to_string();
                    }
                }
                a.emit_tabs();
            }
        });
    }
    {
        let app_c = app_rc.clone();
        let tid = tab_id.to_string();
        wv.connect_notify_local(Some("uri"), move |view, _| {
            if let Some(uri) = view.uri() {
                let u = uri.to_string();
                let mut a = app_c.borrow_mut();
                if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tid) {
                    if !tab.info.is_internal {
                        tab.info.url = u.clone();
                        tab.info.is_secure = u.starts_with("https://");
                        tab.info.can_go_back = view.can_go_back();
                        tab.info.can_go_forward = view.can_go_forward();
                        let dom = extract_domain(&u);
                        if !dom.is_empty() {
                            tab.info.favicon =
                                format!("https://www.google.com/s2/favicons?domain={dom}&sz=32");
                        }
                    }
                }
                a.save_session();
                a.emit_tabs();
            }
        });
    }
    {
        let app_c = app_rc.clone();
        let tid = tab_id.to_string();
        wv.connect_notify_local(Some("is-playing-audio"), move |view, _| {
            let mut a = app_c.borrow_mut();
            if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tid) {
                tab.info.is_audible = view.is_playing_audio();
            }
            a.emit_tabs();
        });
    }
    {
        let app_c = app_rc.clone();
        let tid = tab_id.to_string();
        wv.connect_load_changed(move |view, ev| {
            let mut a = app_c.borrow_mut();
            let mut finished_url: Option<(String, String, bool, u16)> = None;
            if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tid) {
                if tab.info.is_internal {
                    return;
                }
                match ev {
                    LoadEvent::Started | LoadEvent::Redirected => {
                        tab.info.is_loading = true;
                    }
                    LoadEvent::Finished => {
                        tab.info.is_loading = false;
                        tab.info.can_go_back = view.can_go_back();
                        tab.info.can_go_forward = view.can_go_forward();
                        finished_url = Some((
                            tab.info.url.clone(),
                            tab.info.title.clone(),
                            tab.info.is_incognito,
                            tab.info.volume,
                        ));
                    }
                    _ => {}
                }
            }
            if let Some((url, title, incog, vol)) = finished_url {
                if !incog && (url.starts_with("http://") || url.starts_with("https://")) {
                    a.storage.record_visit(&url, &title);
                    let snap = a.storage.snapshot();
                    a.emit(&BackendEvent::HistoryUpdated {
                        history: snap.history,
                        top_sites: snap.top_sites,
                    });
                }
                let dom = extract_domain(&url);
                if !dom.is_empty() && a.storage.is_dark_site(&dom) {
                    a.run_script_on_tab(&tid, AdBlockEngine::site_dark_mode_script(true));
                }
                if vol != 100 {
                    let js = AdBlockEngine::tab_volume_script(vol);
                    a.run_script_on_tab(&tid, &js);
                }
                if a.storage.snapshot().settings.sponsorblock_enabled {
                    if let Some(vid) = extract_youtube_video_id(&url) {
                        if let Some(cached) = a.sponsorblock_cache.get(&vid).cloned() {
                            if !cached.is_empty() {
                                if let Some(nonce) = a.tab_ipc_nonce(&tid) {
                                    let js = AdBlockEngine::sponsorblock_script(&vid, &cached, &nonce);
                                    a.run_script_on_tab(&tid, &js);
                                }
                            }
                        } else {
                            let tx_sb = a.tx.clone();
                            let tid_sb = tid.clone();
                            a.rt_handle.spawn(async move {
                                let segs = updater::fetch_sponsorblock_segments(&vid).await;
                                let _ = tx_sb.send(AppEvent::SponsorBlockReady {
                                    tab_id: tid_sb,
                                    video_id: vid,
                                    segments: segs,
                                });
                            });
                        }
                    }
                }
            }
            a.emit_tabs();
        });
    }

    // Página de erro própria do Aegis (nunca mostra erro genérico feio do WebKit)
    {
        let app_c = app_rc.clone();
        let tid = tab_id.to_string();
        wv.connect_load_failed(move |_, _, failing_uri, err| {
            let msg = err.message().to_lowercase();
            if msg.contains("cancel") || msg.contains("interrupted by policy") {
                return true;
            }
            let (code, reason) = if msg.contains("resolve") || msg.contains("name or service") {
                (
                    "AEGIS_DNS_NAO_ENCONTRADO",
                    "O endereço digitado não foi encontrado na internet (DNS). Verifique se o nome do site está escrito corretamente.",
                )
            } else if msg.contains("timed out") || msg.contains("timeout") {
                (
                    "AEGIS_TEMPO_ESGOTADO",
                    "O site demorou demais para responder e a conexão expirou.",
                )
            } else if msg.contains("refused") || msg.contains("connect") {
                (
                    "AEGIS_CONEXAO_RECUSADA",
                    "Não foi possível estabelecer conexão com o servidor deste site.",
                )
            } else {
                (
                    "AEGIS_ERRO_CONEXAO",
                    "Não foi possível carregar esta página no momento.",
                )
            };
            app_c
                .borrow_mut()
                .show_error_page(&tid, failing_uri, code, reason);
            true
        });
    }

    // Política de navegação: bloqueia esquemas perigosos, domínios suspeitos (com "Entrar mesmo assim") e intercepta downloads
    {
        let app_c = app_rc.clone();
        let tid = tab_id.to_string();
        wv.connect_decide_policy(move |_, decision, dtype| match dtype {
            PolicyDecisionType::NavigationAction | PolicyDecisionType::NewWindowAction => {
                if let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() {
                    if let Some(req) = nav.request() {
                        if let Some(uri) = req.uri() {
                            let u = uri.to_string();
                            if security::is_dangerous_scheme(&u) {
                                decision.ignore();
                                app_c.borrow().security.record(
                                    RiskLevel::High,
                                    "scheme_blocked",
                                    "Esquema de navegação perigoso bloqueado",
                                );
                                return true;
                            }
                            if dtype == PolicyDecisionType::NewWindowAction {
                                decision.ignore();
                                let incog = app_c
                                    .borrow()
                                    .tabs
                                    .iter()
                                    .find(|t| t.info.id == tid)
                                    .map(|t| t.info.is_incognito)
                                    .unwrap_or(false);
                                create_tab(&app_c, Some(u), incog, true);
                                return true;
                            }
                            let dom = extract_domain(&u);
                            let should_block = {
                                let a = app_c.borrow();
                                a.adblock.is_enabled()
                                    && !dom.is_empty()
                                    && a.adblock.should_block_host(&dom)
                                    && !a.adblock.is_site_allowed(&dom)
                                    && !a.bypassed_domains.read().contains(&dom)
                            };
                            if should_block {
                                decision.ignore();
                                app_c.borrow_mut().show_blocked_page(
                                    &tid,
                                    &u,
                                    "Este site está listado como domínio suspeito, rastreador ou bloqueado no Aegis.",
                                );
                                return true;
                            }
                        }
                    }
                }
                false
            }
            PolicyDecisionType::Response => {
                if let Some(resp_dec) = decision.downcast_ref::<ResponsePolicyDecision>() {
                    if !resp_dec.is_mime_type_supported() {
                        if let Some(req) = resp_dec.request() {
                            if let Some(uri) = req.uri() {
                                let u = uri.to_string();
                                let suggested = resp_dec
                                    .response()
                                    .and_then(|r| r.suggested_filename())
                                    .map(|s| s.to_string());
                                let a = app_c.borrow();
                                if a.storage.snapshot().settings.accelerated_downloads
                                    && (u.starts_with("http://") || u.starts_with("https://"))
                                {
                                    decision.ignore();
                                    let cfg = a.storage.snapshot().settings;
                                    if let Some(reason) = a.assess_download_risk(&u, suggested.as_deref()) {
                                        a.downloader.queue_risky_download(
                                            u,
                                            suggested,
                                            cfg.download_dir,
                                            cfg.download_threads,
                                            None,
                                            None,
                                            reason,
                                        );
                                        a.toast("info", "Download sinalizado como risco em Downloads (Ctrl+J)");
                                    } else {
                                        a.downloader.start_download(
                                            u,
                                            suggested,
                                            cfg.download_dir,
                                            cfg.download_threads,
                                        );
                                        a.toast("success", "Download iniciado");
                                    }
                                    return true;
                                }
                            }
                        }
                    }
                }
                false
            }
            _ => false,
        });
    }

    // Permissões de sites (sem bloquear pop-ups/notificações por padrão)
    {
        let storage_perm = app_rc.borrow().storage.clone();
        wv.connect_permission_request(move |view, req| {
            let uri = view.uri().map(|u| u.to_string()).unwrap_or_default();
            let dom = extract_domain(&uri);
            let kind = if req.is::<NotificationPermissionRequest>() {
                Some("notifications")
            } else if req.is::<GeolocationPermissionRequest>() {
                Some("geolocation")
            } else if req.is::<UserMediaPermissionRequest>() {
                Some("camera")
            } else {
                None
            };
            if let Some(k) = kind {
                let pref = storage_perm.get_site_permission(&dom, k);
                match pref.as_str() {
                    "allow" => {
                        req.allow();
                        return true;
                    }
                    "deny" => {
                        req.deny();
                        return true;
                    }
                    _ => return false,
                }
            }
            false
        });
    }

    // Tela cheia de vídeos
    {
        let app_c = app_rc.clone();
        wv.connect_enter_fullscreen(move |_| {
            app_c.borrow_mut().set_fullscreen(true);
            false
        });
    }
    {
        let app_c = app_rc.clone();
        wv.connect_leave_fullscreen(move |_| {
            app_c.borrow_mut().set_fullscreen(false);
            false
        });
    }

    overlay.add_overlay(&wv);
    wv.load_uri(initial_url);

    {
        let mut a = app_rc.borrow_mut();
        if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.webview = Some(wv);
            tab.info.is_suspended = false;
        }
        a.relayout();
    }
}

fn create_tab(
    app_rc: &Rc<RefCell<LinuxBrowserApp>>,
    initial_url: Option<String>,
    incognito: bool,
    switch: bool,
) -> String {
    let id = Uuid::new_v4().to_string();
    let target = initial_url.unwrap_or_else(|| "aegis://newtab".to_string());
    let is_internal = target.starts_with("aegis://");

    let title = if incognito && is_internal {
        "Aba anônima".to_string()
    } else if target == "aegis://history" {
        "Histórico".to_string()
    } else if target == "aegis://downloads" {
        "Downloads".to_string()
    } else if target == "aegis://settings" {
        "Configurações".to_string()
    } else if is_internal {
        "Nova aba".to_string()
    } else {
        extract_domain(&target)
    };

    {
        let mut a = app_rc.borrow_mut();
        let record = LinuxTab {
            info: TabInfo {
                id: id.clone(),
                workspace_id: a.active_workspace_id.clone(),
                title,
                url: target.clone(),
                favicon: String::new(),
                is_loading: !is_internal,
                can_go_back: false,
                can_go_forward: false,
                is_incognito: incognito,
                is_pinned: false,
                is_suspended: false,
                is_internal,
                blocked_count: 0,
                is_secure: target.starts_with("https://") || is_internal,
                zoom: 1.0,
                is_audible: false,
                is_muted: false,
                volume: 100,
            },
            webview: None,
            last_active: Instant::now(),
            pending_url: None,
            ipc_nonce: Uuid::new_v4().simple().to_string(),
        };
        a.tabs.push(record);
        if switch {
            a.active_tab_id = id.clone();
        }
        a.save_session();
        a.relayout();
        a.emit_tabs();
    }

    if !is_internal {
        create_tab_webview(app_rc, &id, &target);
    }
    id
}

fn wake_lazy_tab(app_rc: &Rc<RefCell<LinuxBrowserApp>>, id: &str) {
    let url_to_load = {
        let mut a = app_rc.borrow_mut();
        a.tabs.iter_mut().find(|t| t.info.id == id).and_then(|tab| {
            if tab.webview.is_none() && !tab.info.is_internal {
                tab.info.is_suspended = false;
                tab.info.is_loading = true;
                Some(tab.pending_url.take().unwrap_or_else(|| tab.info.url.clone()))
            } else {
                None
            }
        })
    };
    if let Some(u) = url_to_load {
        create_tab_webview(app_rc, id, &u);
    }
}

fn navigate_tab(app_rc: &Rc<RefCell<LinuxBrowserApp>>, tab_id: &str, raw_input: &str) {
    let settings = app_rc.borrow().storage.snapshot().settings;
    let mut resolved = resolve_omnibox_input(raw_input, &settings.search_engine);
    if settings.strip_tracking_params
        && (resolved.starts_with("http://") || resolved.starts_with("https://"))
    {
        resolved = strip_tracking_params(&resolved);
    }
    let is_internal = resolved.starts_with("aegis://");

    if !is_internal {
        let dom = extract_domain(&resolved);
        let blocked = {
            let a = app_rc.borrow();
            a.adblock.is_enabled()
                && !dom.is_empty()
                && a.adblock.should_block_host(&dom)
                && !a.adblock.is_site_allowed(&dom)
                && !a.bypassed_domains.read().contains(&dom)
        };
        if blocked {
            app_rc.borrow_mut().show_blocked_page(
                tab_id,
                &resolved,
                "Este site está listado como domínio suspeito, rastreador ou bloqueado no Aegis.",
            );
            return;
        }
    }

    let mut existing_wv: Option<WebView> = None;
    let mut need_create = false;
    {
        let mut a = app_rc.borrow_mut();
        if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.url = resolved.clone();
            tab.info.is_internal = is_internal;
            tab.info.is_secure = resolved.starts_with("https://") || is_internal;
            tab.last_active = Instant::now();
            if is_internal {
                tab.info.is_loading = false;
                tab.info.title = match resolved.as_str() {
                    "aegis://history" => "Histórico".to_string(),
                    "aegis://downloads" => "Downloads".to_string(),
                    "aegis://settings" => "Configurações".to_string(),
                    u if u.starts_with("aegis://blocked") => "Site bloqueado".to_string(),
                    u if u.starts_with("aegis://error") => "Página não encontrada".to_string(),
                    _ => {
                        if tab.info.is_incognito {
                            "Aba anônima".to_string()
                        } else {
                            "Nova aba".to_string()
                        }
                    }
                };
            } else {
                tab.info.is_loading = true;
                if let Some(ref wv) = tab.webview {
                    existing_wv = Some(wv.clone());
                } else {
                    need_create = true;
                }
            }
        }
        a.save_session();
        a.relayout();
        a.emit_tabs();
    }

    if let Some(wv) = existing_wv {
        wv.load_uri(&resolved);
    } else if need_create {
        create_tab_webview(app_rc, tab_id, &resolved);
    }
}

fn close_tab(app_rc: &Rc<RefCell<LinuxBrowserApp>>, id: &str) {
    let mut need_new_blank = false;
    let mut switch_next: Option<String> = None;
    {
        let mut a = app_rc.borrow_mut();
        if a.split_tab_id.as_deref() == Some(id) {
            a.split_tab_id = None;
        }
        if let Some(pos) = a.tabs.iter().position(|t| t.info.id == id) {
            let removed = a.tabs.remove(pos);
            if !removed.info.is_internal {
                a.closed_tabs
                    .push((removed.info.url.clone(), removed.info.is_incognito));
                if a.closed_tabs.len() > 25 {
                    a.closed_tabs.remove(0);
                }
            }
            if let Some(wv) = removed.webview {
                a.overlay.remove(&wv);
            }
            a.adblock.remove_tab_count(id);
            let ws_has = a
                .tabs
                .iter()
                .any(|t| t.info.workspace_id == a.active_workspace_id);
            if !ws_has {
                need_new_blank = true;
            } else if a.active_tab_id == id {
                switch_next = a
                    .tabs
                    .iter()
                    .find(|t| t.info.workspace_id == a.active_workspace_id)
                    .map(|t| t.info.id.clone())
                    .or_else(|| a.tabs.first().map(|t| t.info.id.clone()));
            } else {
                a.save_session();
                a.relayout();
                a.emit_tabs();
            }
        }
    }
    if need_new_blank {
        create_tab(app_rc, None, false, true);
    } else if let Some(next_id) = switch_next {
        switch_tab(app_rc, &next_id);
    }
}

fn switch_tab(app_rc: &Rc<RefCell<LinuxBrowserApp>>, id: &str) {
    let need_wake = {
        let mut a = app_rc.borrow_mut();
        let Some(ws_id) = a
            .tabs
            .iter()
            .find(|t| t.info.id == id)
            .map(|t| t.info.workspace_id.clone())
        else {
            return;
        };
        a.active_workspace_id = ws_id;
        if a.split_tab_id.as_deref() == Some(id) {
            a.split_tab_id = Some(a.active_tab_id.clone());
        }
        a.active_tab_id = id.to_string();
        let mut wake = false;
        if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == id) {
            tab.last_active = Instant::now();
            if tab.webview.is_none() && !tab.info.is_internal {
                wake = true;
            }
        }
        a.relayout();
        a.emit_tabs();
        wake
    };
    if need_wake {
        wake_lazy_tab(app_rc, id);
    }
}

fn handle_ui_message(app_rc: &Rc<RefCell<LinuxBrowserApp>>, raw: &str) {
    let Ok(cmd) = serde_json::from_str::<UiCommand>(raw) else {
        return;
    };

    match cmd {
        UiCommand::Init => {
            let urls = {
                let mut a = app_rc.borrow_mut();
                a.ui_ready = true;
                std::mem::take(&mut a.startup_urls)
            };
            if !urls.is_empty() {
                let first_id = app_rc.borrow().active_tab_id.clone();
                navigate_tab(app_rc, &first_id, &urls[0]);
                for u in urls.into_iter().skip(1) {
                    let mut a = app_rc.borrow_mut();
                    let dom = extract_domain(&u);
                    let ws_id = a.active_workspace_id.clone();
                    a.tabs.push(LinuxTab {
                        info: TabInfo {
                            id: Uuid::new_v4().to_string(),
                            workspace_id: ws_id,
                            title: if dom.is_empty() { u.clone() } else { dom.clone() },
                            url: u.clone(),
                            favicon: format!("https://www.google.com/s2/favicons?domain={dom}&sz=32"),
                            is_loading: false,
                            can_go_back: false,
                            can_go_forward: false,
                            is_incognito: false,
                            is_pinned: false,
                            is_suspended: true,
                            is_internal: false,
                            blocked_count: 0,
                            is_secure: u.starts_with("https://"),
                            zoom: 1.0,
                            is_audible: false,
                            is_muted: false,
                            volume: 100,
                        },
                        webview: None,
                        last_active: Instant::now(),
                        pending_url: Some(u),
                        ipc_nonce: Uuid::new_v4().simple().to_string(),
                    });
                }
            }
            app_rc.borrow().emit_full_state();
        }
        UiCommand::NewTab { url, incognito } => {
            create_tab(app_rc, url, incognito, true);
        }
        UiCommand::CloseTab { id } => close_tab(app_rc, &id),
        UiCommand::SwitchTab { id } => switch_tab(app_rc, &id),
        UiCommand::ReorderTab { from_id, to_id } => {
            let mut a = app_rc.borrow_mut();
            if from_id != to_id {
                if let (Some(f), Some(t)) = (
                    a.tabs.iter().position(|x| x.info.id == from_id),
                    a.tabs.iter().position(|x| x.info.id == to_id),
                ) {
                    let item = a.tabs.remove(f);
                    a.tabs.insert(t, item);
                    a.emit_tabs();
                }
            }
        }
        UiCommand::ToggleMuteTab { id } => {
            let mut a = app_rc.borrow_mut();
            if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == id) {
                tab.info.is_muted = !tab.info.is_muted;
                if let Some(ref wv) = tab.webview {
                    wv.set_is_muted(tab.info.is_muted);
                }
            }
            a.emit_tabs();
        }
        UiCommand::SetTabVolume { id, volume } => {
            let clamped = volume.min(200);
            let mut a = app_rc.borrow_mut();
            let mut run_js = false;
            if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == id) {
                tab.info.volume = clamped;
                let want_muted = clamped == 0;
                tab.info.is_muted = want_muted;
                if let Some(ref wv) = tab.webview {
                    wv.set_is_muted(want_muted);
                }
                run_js = !tab.info.is_internal;
            }
            if run_js {
                let js = AdBlockEngine::tab_volume_script(clamped);
                a.run_script_on_tab(&id, &js);
            }
            a.emit_tabs();
        }
        UiCommand::ReopenClosedTab => {
            let popped = app_rc.borrow_mut().closed_tabs.pop();
            if let Some((url, incog)) = popped {
                create_tab(app_rc, Some(url), incog, true);
            }
        }
        UiCommand::DuplicateTab { id } => {
            let dup = app_rc
                .borrow()
                .tabs
                .iter()
                .find(|t| t.info.id == id)
                .map(|t| (t.info.url.clone(), t.info.is_incognito));
            if let Some((url, incog)) = dup {
                create_tab(app_rc, Some(url), incog, true);
            }
        }
        UiCommand::TogglePinTab { id } => {
            let mut a = app_rc.borrow_mut();
            if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == id) {
                tab.info.is_pinned = !tab.info.is_pinned;
            }
            a.tabs.sort_by_key(|t| !t.info.is_pinned);
            a.emit_tabs();
        }
        UiCommand::Navigate { tab_id, input } => navigate_tab(app_rc, &tab_id, &input),
        UiCommand::GoBack { tab_id } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    wv.go_back();
                }
            }
        }
        UiCommand::GoForward { tab_id } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    wv.go_forward();
                }
            }
        }
        UiCommand::Reload { tab_id } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    wv.reload();
                }
            }
        }
        UiCommand::Stop { tab_id } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    wv.stop_loading();
                }
            }
        }
        UiCommand::SuspendTab { tab_id } => app_rc.borrow_mut().suspend_tab(&tab_id),
        UiCommand::ZoomSet { tab_id, factor } => {
            let clamped = factor.clamp(0.5, 2.5);
            let mut a = app_rc.borrow_mut();
            if let Some(tab) = a.tabs.iter_mut().find(|t| t.info.id == tab_id) {
                tab.info.zoom = clamped;
                if let Some(ref wv) = tab.webview {
                    wv.set_zoom_level(clamped);
                }
            }
            a.emit_tabs();
        }
        UiCommand::FindInPage { tab_id, query, backwards } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    if let Some(fc) = wv.find_controller() {
                        let mut flags = FindOptions::CASE_INSENSITIVE | FindOptions::WRAP_AROUND;
                        if backwards {
                            flags |= FindOptions::BACKWARDS;
                        }
                        fc.search(&query, flags.bits(), 500);
                    }
                }
            }
        }
        UiCommand::FindClear { tab_id } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    if let Some(fc) = wv.find_controller() {
                        fc.search_finish();
                    }
                }
            }
        }
        UiCommand::ToggleFullscreen => {
            let next = !app_rc.borrow().fullscreen;
            app_rc.borrow_mut().set_fullscreen(next);
        }
        UiCommand::ToggleSplitView { tab_id } => {
            let wake_id = {
                let mut a = app_rc.borrow_mut();
                if let Some(tid) = tab_id {
                    a.split_tab_id = if tid == a.active_tab_id { None } else { Some(tid) };
                } else if a.split_tab_id.is_some() {
                    a.split_tab_id = None;
                } else {
                    let other = a
                        .tabs
                        .iter()
                        .find(|t| {
                            t.info.id != a.active_tab_id
                                && t.info.workspace_id == a.active_workspace_id
                                && !t.info.is_internal
                        })
                        .map(|t| t.info.id.clone());
                    if let Some(oid) = other {
                        a.split_tab_id = Some(oid);
                    } else {
                        a.toast("info", "Abra mais uma aba com um site para dividir a tela");
                    }
                }
                a.relayout();
                a.emit_tabs();
                a.split_tab_id.clone()
            };
            if let Some(sid) = wake_id {
                wake_lazy_tab(app_rc, &sid);
            }
        }
        UiCommand::SwapSplitView => {
            let mut a = app_rc.borrow_mut();
            if let Some(sid) = a.split_tab_id.take() {
                let old = a.active_tab_id.clone();
                a.active_tab_id = sid;
                a.split_tab_id = Some(old);
                a.relayout();
                a.emit_tabs();
            }
        }
        UiCommand::CloseSplitView => {
            let mut a = app_rc.borrow_mut();
            a.split_tab_id = None;
            a.relayout();
            a.emit_tabs();
        }
        UiCommand::SwitchWorkspace { id } => {
            let target = {
                let mut a = app_rc.borrow_mut();
                a.active_workspace_id = id.clone();
                a.split_tab_id = None;
                a.tabs
                    .iter()
                    .find(|t| t.info.workspace_id == id)
                    .map(|t| t.info.id.clone())
            };
            if let Some(tid) = target {
                switch_tab(app_rc, &tid);
            } else {
                create_tab(app_rc, None, false, true);
            }
        }
        UiCommand::CreateWorkspace { name } => {
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() {
                return;
            }
            {
                let mut a = app_rc.borrow_mut();
                let ws = a.storage.add_workspace(&trimmed);
                a.active_workspace_id = ws.id;
                a.split_tab_id = None;
            }
            create_tab(app_rc, None, false, true);
        }
        UiCommand::DeleteWorkspace { id } => {
            if id == "default" {
                return;
            }
            let mut a = app_rc.borrow_mut();
            for t in &mut a.tabs {
                if t.info.workspace_id == id {
                    t.info.workspace_id = "default".to_string();
                }
            }
            a.storage.delete_workspace(&id);
            if a.active_workspace_id == id {
                a.active_workspace_id = "default".to_string();
            }
            a.emit_tabs();
        }
        UiCommand::CaptureScreenshot { tab_id } => {
            let wv_opt = app_rc
                .borrow()
                .tabs
                .iter()
                .find(|t| t.info.id == tab_id && !t.info.is_internal)
                .and_then(|t| t.webview.clone());
            if let Some(wv) = wv_opt {
                let app_c = app_rc.clone();
                let alloc = wv.allocation();
                wv.snapshot(
                    SnapshotRegion::Visible,
                    SnapshotOptions::NONE,
                    None::<&gio::Cancellable>,
                    move |res| {
                        if let Ok(surface) = res {
                            if let Some(pixbuf) = gdk::pixbuf_get_from_surface(
                                &surface,
                                0,
                                0,
                                alloc.width().max(1),
                                alloc.height().max(1),
                            ) {
                                let cb = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
                                cb.set_image(&pixbuf);
                                cb.store();
                                app_c
                                    .borrow()
                                    .toast("success", "Captura copiada — aperte Ctrl+V para colar");
                                return;
                            }
                        }
                        app_c.borrow().toast("error", "Falha ao capturar tela");
                    },
                );
            }
        }
        UiCommand::TogglePictureInPicture { tab_id } => {
            let a = app_rc.borrow();
            if let Some(nonce) = a.tab_ipc_nonce(&tab_id) {
                let js = AdBlockEngine::pip_script(&nonce);
                a.run_script_on_tab(&tab_id, &js);
            }
        }
        UiCommand::SaveNotes { text } => app_rc.borrow().storage.save_notes(text),
        UiCommand::SetSidebar { panel } => {
            let mut a = app_rc.borrow_mut();
            a.sidebar_open = panel.is_some();
            a.relayout();
        }
        UiCommand::SetOverlayOpen { open } => {
            let mut a = app_rc.borrow_mut();
            a.overlay_open = open;
            a.relayout();
        }
        UiCommand::SetTopOffset { height } => {
            let mut a = app_rc.borrow_mut();
            a.top_offset = height.clamp(40, 320);
            a.relayout();
        }
        UiCommand::SetLeftOffset { width } => {
            let mut a = app_rc.borrow_mut();
            a.left_offset = width.clamp(0, 320);
            a.relayout();
        }
        UiCommand::SetVerticalTabs { enabled } => {
            let mut a = app_rc.borrow_mut();
            let mut settings = a.storage.snapshot().settings;
            settings.vertical_tabs = enabled;
            a.left_offset = if enabled { 240 } else { 0 };
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
            a.relayout();
        }
        UiCommand::SetTheme { theme, accent_color } => {
            let a = app_rc.borrow();
            let mut settings = a.storage.snapshot().settings;
            settings.theme = theme.clone();
            settings.accent_color = accent_color;
            if let Some(gtk_s) = gtk::Settings::default() {
                gtk_s.set_gtk_application_prefer_dark_theme(theme != "light");
            }
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
        }
        UiCommand::SetLanguage { lang } => {
            let valid = matches!(lang.as_str(), "pt-BR" | "en" | "es" | "fr" | "de" | "ja");
            let norm = if valid { lang } else { "pt-BR".to_string() };
            let a = app_rc.borrow();
            let mut settings = a.storage.snapshot().settings;
            settings.ui_language = norm.clone();
            settings.translate_target_lang = match norm.as_str() {
                "en" => "en",
                "es" => "es",
                "fr" => "fr",
                "de" => "de",
                "ja" => "ja",
                _ => "pt",
            }
            .to_string();
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
        }
        UiCommand::SetAdblockGlobal { enabled } => {
            let a = app_rc.borrow();
            a.adblock.set_enabled(enabled);
            a.emit(&BackendEvent::AdblockUpdated {
                adblock: a.build_adblock_state(),
            });
            a.toast(
                "info",
                if enabled {
                    "Escudo AdBlock ativado"
                } else {
                    "Escudo AdBlock pausado"
                },
            );
        }
        UiCommand::SetAdblockSiteAllow { domain, allowed } => {
            let a = app_rc.borrow();
            a.adblock.set_site_allowed(&domain, allowed);
            a.sync_adblock_storage();
            a.emit(&BackendEvent::AdblockUpdated {
                adblock: a.build_adblock_state(),
            });
        }
        UiCommand::AddCustomAdblockDomain { domain } => {
            let a = app_rc.borrow();
            a.adblock.add_custom_domain(&domain);
            a.sync_adblock_storage();
            a.emit(&BackendEvent::AdblockUpdated {
                adblock: a.build_adblock_state(),
            });
        }
        UiCommand::RemoveCustomAdblockDomain { domain } => {
            let a = app_rc.borrow();
            a.adblock.remove_custom_domain(&domain);
            a.sync_adblock_storage();
            a.emit(&BackendEvent::AdblockUpdated {
                adblock: a.build_adblock_state(),
            });
        }
        UiCommand::UpdateAdblockLists => {
            let a = app_rc.borrow();
            let ab = a.adblock.clone();
            let tx = a.tx.clone();
            a.toast("info", "Baixando listas de filtros");
            a.rt_handle.spawn(async move {
                let res = ab.update_remote_lists().await;
                let _ = tx.send(AppEvent::AdblockListsUpdated(res));
            });
        }
        UiCommand::DownloadStartUrl { url, threads } => {
            let a = app_rc.borrow();
            if let Err(err) = security::validate_download_url(&url) {
                a.toast("error", err);
                return;
            }
            let cfg = a.storage.snapshot().settings;
            let t = threads.unwrap_or(cfg.download_threads);
            if let Some(reason) = a.assess_download_risk(&url, None) {
                a.downloader
                    .queue_risky_download(url, None, cfg.download_dir, t, None, None, reason);
                a.toast("info", "Download sinalizado como risco em Downloads (Ctrl+J)");
            } else {
                a.downloader.start_download(url, None, cfg.download_dir, t);
                a.toast("success", format!("Download iniciado ({t} conexões)"));
            }
        }
        UiCommand::DownloadPause { id } => app_rc.borrow().downloader.pause(&id),
        UiCommand::DownloadResume { id } => app_rc.borrow().downloader.resume(&id),
        UiCommand::DownloadCancel { id } => app_rc.borrow().downloader.cancel(&id),
        UiCommand::DownloadBypassRisk { id } => {
            let a = app_rc.borrow();
            if a.downloader.bypass_risk_and_start(&id) {
                a.toast("info", "Baixando arquivo mesmo assim...");
            }
        }
        UiCommand::DownloadRemoveItem { id } => app_rc.borrow().downloader.remove_item(&id),
        UiCommand::DownloadOpenFile { id } => app_rc.borrow().downloader.open_file(&id),
        UiCommand::DownloadOpenFolder { id } => app_rc.borrow().downloader.open_folder(&id),
        UiCommand::DownloadClearCompleted => app_rc.borrow().downloader.clear_completed(),
        UiCommand::HistoryClear { scope } => {
            let a = app_rc.borrow();
            a.storage.clear_history(&scope);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::HistoryUpdated {
                history: snap.history,
                top_sites: snap.top_sites,
            });
            a.toast("info", "Histórico limpo");
        }
        UiCommand::HistoryDelete { id } => {
            let a = app_rc.borrow();
            a.storage.delete_history_item(&id);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::HistoryUpdated {
                history: snap.history,
                top_sites: snap.top_sites,
            });
        }
        UiCommand::BookmarkToggle { url, title } => {
            let a = app_rc.borrow();
            let added = a.storage.toggle_bookmark(&url, &title);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::BookmarksUpdated {
                bookmarks: snap.bookmarks,
            });
            a.toast(
                "info",
                if added {
                    "Adicionado aos favoritos"
                } else {
                    "Removido dos favoritos"
                },
            );
        }
        UiCommand::BookmarkDelete { url } => {
            let a = app_rc.borrow();
            a.storage.delete_bookmark(&url);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::BookmarksUpdated {
                bookmarks: snap.bookmarks,
            });
        }
        UiCommand::TopSiteRemove { url } => {
            let a = app_rc.borrow();
            a.storage.remove_top_site(&url);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::HistoryUpdated {
                history: snap.history,
                top_sites: snap.top_sites,
            });
        }
        UiCommand::SettingsSave { settings } => {
            let mut a = app_rc.borrow_mut();
            a.adblock.set_cosmetic_enabled(settings.cosmetic_filtering);
            a.left_offset = if settings.vertical_tabs { 240 } else { 0 };
            if let Some(gtk_s) = gtk::Settings::default() {
                gtk_s.set_gtk_application_prefer_dark_theme(settings.theme != "light");
            }
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
            a.relayout();
            a.toast("success", "Configurações salvas");
        }
        UiCommand::SetSearchEngine { engine } => {
            let a = app_rc.borrow();
            let mut settings = a.storage.snapshot().settings;
            settings.search_engine = engine;
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
        }
        UiCommand::CompleteOnboarding => {
            let a = app_rc.borrow();
            a.storage.set_onboarding_done(true);
            a.emit(&BackendEvent::OnboardingUpdated { onboarding_done: true });
        }
        UiCommand::RefreshDetectedBrowsers => {
            app_rc.borrow().emit(&BackendEvent::DetectedBrowsersUpdated {
                browsers: detect_installed_browsers(),
            });
        }
        UiCommand::ImportFromBrowser {
            browser_id,
            import_bookmarks,
            import_history,
            complete_onboarding,
        } => {
            let a = app_rc.borrow();
            match import_from_browser(&browser_id, import_bookmarks, import_history) {
                Ok((src, bm, hist, top)) => {
                    let (bn, hn, tn) = a.storage.merge_imported_data(bm, hist, top);
                    if complete_onboarding {
                        a.storage.set_onboarding_done(true);
                        a.emit(&BackendEvent::OnboardingUpdated { onboarding_done: true });
                    }
                    let snap = a.storage.snapshot();
                    a.emit(&BackendEvent::BookmarksUpdated { bookmarks: snap.bookmarks });
                    a.emit(&BackendEvent::HistoryUpdated {
                        history: snap.history,
                        top_sites: snap.top_sites,
                    });
                    a.emit(&BackendEvent::ImportCompleted {
                        summary: ImportSummary {
                            source_name: src,
                            bookmarks_imported: bn,
                            history_imported: hn,
                            top_sites_imported: tn,
                        },
                    });
                }
                Err(e) => a.toast("error", e),
            }
        }
        UiCommand::ImportBookmarksHtml { html, complete_onboarding } => {
            let a = app_rc.borrow();
            let bms = parse_html_bookmarks(&html);
            if bms.is_empty() {
                a.toast("error", "Nenhum favorito válido encontrado no HTML");
            } else {
                let (bn, _, _) = a.storage.merge_imported_data(bms, Vec::new(), Vec::new());
                if complete_onboarding {
                    a.storage.set_onboarding_done(true);
                    a.emit(&BackendEvent::OnboardingUpdated { onboarding_done: true });
                }
                let snap = a.storage.snapshot();
                a.emit(&BackendEvent::BookmarksUpdated { bookmarks: snap.bookmarks });
                a.toast("success", format!("{bn} favorito(s) importado(s)"));
            }
        }
        UiCommand::OpenDevTools { tab_id } => {
            if let Some(t) = app_rc.borrow().tabs.iter().find(|t| t.info.id == tab_id) {
                if let Some(ref wv) = t.webview {
                    if let Some(insp) = wv.inspector() {
                        insp.show();
                    }
                }
            }
        }
        UiCommand::NewWindow { url } => spawn_new_window(url.as_deref()),
        UiCommand::MoveTabToNewWindow { id } => {
            let url_opt = app_rc
                .borrow()
                .tabs
                .iter()
                .find(|t| t.info.id == id && !t.info.is_internal)
                .map(|t| t.info.url.clone());
            if let Some(u) = url_opt {
                spawn_new_window(Some(&u));
                close_tab(app_rc, &id);
            }
        }
        UiCommand::ToggleBookmarksBar => {
            let a = app_rc.borrow();
            let mut settings = a.storage.snapshot().settings;
            settings.show_bookmarks_bar = !settings.show_bookmarks_bar;
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
            a.relayout();
        }
        UiCommand::ToggleSiteDarkMode { domain } => {
            let a = app_rc.borrow();
            let enabled = a.storage.toggle_dark_site(&domain);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::DarkSitesUpdated { dark_sites: snap.dark_sites });
            let js = AdBlockEngine::site_dark_mode_script(enabled);
            for tab in &a.tabs {
                if !tab.info.is_internal && extract_domain(&tab.info.url) == domain {
                    if let Some(ref wv) = tab.webview {
                        wv.run_javascript(js, None::<&gio::Cancellable>, |_| {});
                    }
                }
            }
        }
        UiCommand::SetSitePermission { domain, kind, state } => {
            let a = app_rc.borrow();
            a.storage.set_site_permission(&domain, &kind, &state);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::PermissionsUpdated {
                site_permissions: snap.site_permissions,
            });
        }
        UiCommand::ClearSitePermissions { domain } => {
            let a = app_rc.borrow();
            a.storage.clear_site_permissions(&domain);
            let snap = a.storage.snapshot();
            a.emit(&BackendEvent::PermissionsUpdated {
                site_permissions: snap.site_permissions,
            });
        }
        UiCommand::TranslatePage { tab_id, target_lang } => {
            let mut a = app_rc.borrow_mut();
            let tl = if target_lang.trim().is_empty() {
                "pt".to_string()
            } else {
                target_lang.trim().to_string()
            };
            let mut settings = a.storage.snapshot().settings;
            settings.translate_target_lang = tl.clone();
            a.storage.save_settings(settings.clone());
            a.emit(&BackendEvent::SettingsUpdated { settings });
            a.pending_translate_tab = Some((tab_id.clone(), Instant::now()));
            if let Some(nonce) = a.tab_ipc_nonce(&tab_id) {
                let js = AdBlockEngine::translate_collect_script(&tl, &nonce);
                a.run_script_on_tab(&tab_id, &js);
            }
        }
        UiCommand::RestorePageTranslation { tab_id } => {
            let a = app_rc.borrow();
            if let Some(nonce) = a.tab_ipc_nonce(&tab_id) {
                let js = AdBlockEngine::translate_restore_script(&nonce);
                a.run_script_on_tab(&tab_id, &js);
            }
        }
        UiCommand::PasswordSave { domain, url, username, password } => {
            let a = app_rc.borrow();
            a.storage.save_password(domain, url, username, password);
            a.emit(&BackendEvent::PasswordsUpdated {
                passwords: a.storage.list_passwords(),
            });
            a.toast("success", "Senha salva com criptografia");
        }
        UiCommand::PasswordDelete { id } => {
            let a = app_rc.borrow();
            a.storage.delete_password(&id);
            a.emit(&BackendEvent::PasswordsUpdated {
                passwords: a.storage.list_passwords(),
            });
        }
        UiCommand::PasswordFillOnTab { tab_id, username, password } => {
            let a = app_rc.borrow();
            if let Some(nonce) = a.tab_ipc_nonce(&tab_id) {
                let js = AdBlockEngine::password_fill_script(&username, &password, &nonce);
                a.run_script_on_tab(&tab_id, &js);
            }
        }
        UiCommand::PasswordImportCsv { csv } => {
            let a = app_rc.borrow();
            let n = a.storage.import_passwords_csv(&csv);
            a.emit(&BackendEvent::PasswordsUpdated {
                passwords: a.storage.list_passwords(),
            });
            a.toast("success", format!("{n} senha(s) importada(s)"));
        }
        UiCommand::ExportBackup => {
            let a = app_rc.borrow();
            match a.storage.export_backup_to_downloads() {
                Ok(path) => a.toast("success", format!("Backup salvo em {}", path.display())),
                Err(e) => a.toast("error", e),
            }
        }
        UiCommand::ImportBackup { json } => {
            let a = app_rc.borrow();
            match a.storage.import_backup_json(&json) {
                Ok(msg) => {
                    a.emit_full_state();
                    a.toast("success", msg);
                }
                Err(e) => a.toast("error", e),
            }
        }
        UiCommand::CheckForUpdates => {
            let mut a = app_rc.borrow_mut();
            let url = a.storage.snapshot().settings.update_manifest_url;
            a.update_status.checking = true;
            let st = a.update_status.clone();
            a.emit(&BackendEvent::UpdateStatusChanged { status: st });
            let tx = a.tx.clone();
            a.rt_handle.spawn(async move {
                let res = updater::check_for_updates(&url).await;
                let _ = tx.send(AppEvent::UpdateChecked(res));
            });
        }
        UiCommand::InstallUpdate => {
            let mut a = app_rc.borrow_mut();
            let Some(dl_url) = a.update_status.download_url.clone() else {
                return;
            };
            a.update_status.downloading = true;
            let st = a.update_status.clone();
            a.emit(&BackendEvent::UpdateStatusChanged { status: st });
            let tx = a.tx.clone();
            a.rt_handle.spawn(async move {
                let res = updater::download_and_stage_update(&dl_url, None).await;
                let _ = tx.send(AppEvent::UpdateStaged(res));
            });
        }
        UiCommand::OpenDefaultBrowserSettings => {
            let ok = std::process::Command::new("xdg-settings")
                .args(["set", "default-web-browser", "aegis-browser.desktop"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            let a = app_rc.borrow();
            if ok {
                a.toast("success", "Aegis definido como navegador padrão no Linux!");
            } else {
                a.toast(
                    "info",
                    "Execute installer/install-linux.sh primeiro para registrar o Aegis no xdg-settings",
                );
            }
        }
        UiCommand::PrintPage { tab_id } => {
            let a = app_rc.borrow();
            if let Some(t) = a.tabs.iter().find(|t| t.info.id == tab_id && !t.info.is_internal) {
                if let Some(ref wv) = t.webview {
                    let op = PrintOperation::new(wv);
                    let _ = op.run_dialog(Some(&a.window));
                }
            }
        }
        UiCommand::ClearBrowsingData {
            range,
            clear_history,
            clear_cache,
            clear_cookies,
        } => {
            let a = app_rc.borrow();
            if clear_history {
                let scope = match range.as_str() {
                    "1h" => "hour",
                    "24h" => "day",
                    _ => "all",
                };
                a.storage.clear_history(scope);
                let snap = a.storage.snapshot();
                a.emit(&BackendEvent::HistoryUpdated {
                    history: snap.history,
                    top_sites: snap.top_sites,
                });
            }
            if clear_cache || clear_cookies {
                if let Some(ctx) = WebContext::default() {
                    if let Some(dm) = ctx.website_data_manager() {
                        let mut types = WebsiteDataTypes::empty();
                        if clear_cache {
                            types |= WebsiteDataTypes::MEMORY_CACHE
                                | WebsiteDataTypes::DISK_CACHE
                                | WebsiteDataTypes::OFFLINE_APPLICATION_CACHE;
                        }
                        if clear_cookies {
                            types |= WebsiteDataTypes::COOKIES
                                | WebsiteDataTypes::LOCAL_STORAGE
                                | WebsiteDataTypes::SESSION_STORAGE
                                | WebsiteDataTypes::INDEXEDDB_DATABASES;
                        }
                        let secs = match range.as_str() {
                            "1h" => 3600,
                            "24h" => 86400,
                            "7d" => 7 * 86400,
                            _ => 0,
                        };
                        let tx = a.tx.clone();
                        dm.clear(
                            types,
                            gtk::glib::TimeSpan::from_seconds(secs),
                            None::<&gio::Cancellable>,
                            move |res| {
                                let _ = tx.send(AppEvent::BrowsingDataCleared(res.is_ok()));
                            },
                        );
                        return;
                    }
                }
            }
            a.toast("success", "Dados de navegação limpos");
        }
        UiCommand::ProceedBlockedUrl { tab_id, url } => {
            if !security::is_safe_web_url(&url, false) {
                return;
            }
            let dom = extract_domain(&url);
            if !dom.is_empty() {
                app_rc.borrow().bypassed_domains.write().insert(dom);
            }
            navigate_tab(app_rc, &tab_id, &url);
        }
    }
}

fn spawn_new_window(url: Option<&str>) {
    if let Ok(exe) = std::env::current_exe() {
        let mut cmd = std::process::Command::new(exe);
        cmd.arg("--new-window");
        if let Some(u) = url {
            if !u.trim().is_empty() && !u.starts_with("aegis://") {
                cmd.arg(u);
            }
        }
        let _ = cmd.spawn();
    }
}

fn apply_window_icon(window: &gtk::Window) {
    let loader = gdk_pixbuf::PixbufLoader::new();
    if loader.write(LOGO_PNG_BYTES).is_ok() && loader.close().is_ok() {
        if let Some(pixbuf) = loader.pixbuf() {
            window.set_icon(Some(&pixbuf));
        }
    }
}
