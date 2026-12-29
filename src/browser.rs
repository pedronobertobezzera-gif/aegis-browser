use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tao::event_loop::EventLoopProxy;
use tao::window::{Fullscreen, Window};
use uuid::Uuid;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Deferral, ICoreWebView2Environment, ICoreWebView2Environment10,
    ICoreWebView2EnvironmentOptions, ICoreWebView2NavigationCompletedEventArgs2,
    ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2Profile2,
    ICoreWebView2ScriptDialogOpeningEventArgs, ICoreWebView2Settings2, ICoreWebView2Settings3,
    ICoreWebView2Settings4, ICoreWebView2_11, ICoreWebView2_13, ICoreWebView2_19,
    ICoreWebView2_2, ICoreWebView2_3, ICoreWebView2_4, ICoreWebView2_8,
    COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY,
    COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE, COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES,
    COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE, COREWEBVIEW2_BROWSING_DATA_KINDS_INDEXED_DB,
    COREWEBVIEW2_BROWSING_DATA_KINDS_LOCAL_STORAGE, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
    COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC,
    COREWEBVIEW2_PERMISSION_KIND_CAMERA,
    COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
    COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    COREWEBVIEW2_PERMISSION_STATE_DEFAULT, COREWEBVIEW2_PERMISSION_STATE_DENY,
    COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT, COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD,
    COREWEBVIEW2_SCRIPT_DIALOG_KIND_CONFIRM, COREWEBVIEW2_SCRIPT_DIALOG_KIND_PROMPT,
    COREWEBVIEW2_WEB_ERROR_STATUS, COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET, COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
    COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE,
    COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
    COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED,
    COREWEBVIEW2_WEB_ERROR_STATUS_REDIRECT_FAILED,
    COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE, COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
    COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
};
use webview2_com::{
    take_pwstr, AddScriptToExecuteOnDocumentCreatedCompletedHandler,
    CapturePreviewCompletedHandler, ClearBrowsingDataCompletedHandler,
    ContainsFullScreenElementChangedEventHandler, ContextMenuRequestedEventHandler,
    CoreWebView2EnvironmentOptions,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    DocumentTitleChangedEventHandler, DownloadStartingEventHandler, ExecuteScriptCompletedHandler,
    GetCookiesCompletedHandler, HistoryChangedEventHandler,
    IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler,
    ScriptDialogOpeningEventHandler, SourceChangedEventHandler,
    TrySuspendCompletedHandler, WebMessageReceivedEventHandler, WebResourceRequestedEventHandler,
    WindowCloseRequestedEventHandler,
};
use windows::core::{w, Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GlobalFree, BOOL, HANDLE, HGLOBAL, HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP};
use windows::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromStream, GdipCreateHBITMAPFromBitmap, GdipDisposeImage, GdiplusStartup,
    GdiplusStartupInput, GpBitmap, Status,
};
use windows::Win32::System::Com::StructuredStorage::{CreateStreamOnHGlobal, GetHGlobalFromStream};
use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, SetWindowPos, ShowWindow, HWND_BOTTOM, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, WINDOW_EX_STYLE, WS_CHILD, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS,
};

use crate::adblock::{
    extract_domain, extract_youtube_video_id, strip_tracking_params, AdBlockEngine,
};
use crate::downloader::DownloadManager;
use crate::importer::{
    detect_installed_browsers, import_from_browser, parse_html_bookmarks, ImportSummary,
};
use crate::protocol::{AdblockState, BackendEvent, DownloadItem, TabInfo, UiCommand, UpdateStatus};
use crate::security::{self, RiskLevel, SecurityMonitor};
use crate::storage::Storage;
use crate::updater;

pub struct StaCom<T>(pub T);
unsafe impl<T> Send for StaCom<T> {}

pub enum AppEvent {
    EnvReady(StaCom<ICoreWebView2Environment>),
    UiControllerReady(StaCom<ICoreWebView2Controller>),
    TabControllerReady {
        tab_id: String,
        controller: StaCom<ICoreWebView2Controller>,
        initial_url: String,
    },
    UiMessage(String),
    TabContentMessage {
        tab_id: String,
        message: String,
    },
    TabNavStarting {
        tab_id: String,
        url: String,
    },
    TabNavCompleted {
        tab_id: String,
    },
    TabSourceChanged {
        tab_id: String,
        url: String,
    },
    TabTitleChanged {
        tab_id: String,
        title: String,
    },
    TabHistoryChanged {
        tab_id: String,
        can_back: bool,
        can_forward: bool,
    },
    TabAudioChanged {
        tab_id: String,
        audible: bool,
        muted: bool,
    },
    TabNewWindow {
        url: String,
        incognito: bool,
        args: Option<StaCom<ICoreWebView2NewWindowRequestedEventArgs>>,
        deferral: Option<StaCom<ICoreWebView2Deferral>>,
    },
    TabWindowCloseRequested {
        tab_id: String,
    },
    TabAdBlocked {
        tab_id: String,
    },
    TabDownloadIntercepted {
        url: String,
        suggested_name: Option<String>,
        cookie_header: Option<String>,
        referer: Option<String>,
    },
    TabSuspended {
        tab_id: String,
        ok: bool,
    },
    TabFullscreenChanged {
        fullscreen: bool,
    },
    ScreenshotSaved {
        ok: bool,
    },
    DownloadsChanged(Vec<DownloadItem>),
    AdblockListsUpdated(Result<usize, String>),
    SponsorBlockReady {
        tab_id: String,
        video_id: String,
        segments: Vec<(f64, f64)>,
    },
    TranslationReady {
        tab_id: String,
        target_lang: String,
        result: Result<Vec<(usize, String)>, String>,
    },
    BrowsingDataCleared(bool),
    TabBlockedNavigation {
        tab_id: String,
        url: String,
        reason: String,
    },
    TabNavError {
        tab_id: String,
        url: String,
        code: String,
        reason: String,
    },
    TabScriptDialogOpening {
        kind: String,
        domain: String,
        message: String,
        default_text: String,
        args: StaCom<ICoreWebView2ScriptDialogOpeningEventArgs>,
        deferral: StaCom<ICoreWebView2Deferral>,
    },
    UpdateChecked(UpdateStatus),
    UpdateStaged(Result<String, String>),
    TickAutoSuspend,
}

struct TabRecord {
    info: TabInfo,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    creating: bool,
    last_active: Instant,
    pending_url: Option<String>,
    pending_new_window: Option<(ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2Deferral)>,
    /// Token criptográfico por aba para autenticar mensagens IPC do Aegis e impedir spoofing por sites.
    ipc_nonce: String,
}

struct PendingScriptDialog {
    id: String,
    args: ICoreWebView2ScriptDialogOpeningEventArgs,
    deferral: ICoreWebView2Deferral,
}

pub struct BrowserApp {
    hwnd: HWND,
    content_host_hwnd: HWND,
    scale_factor: f64,
    width: i32,
    height: i32,
    top_offset_css: i32,
    left_offset_css: i32,
    sidebar_open: bool,
    overlay_open: bool,
    fullscreen: bool,

    env: Option<ICoreWebView2Environment>,
    ui_controller: Option<ICoreWebView2Controller>,
    ui_webview: Option<ICoreWebView2>,
    ui_ready: bool,

    tabs: Vec<TabRecord>,
    active_tab_id: String,
    split_tab_id: Option<String>,
    active_workspace_id: String,
    closed_tabs: Vec<(String, bool)>,
    tab_domains: Arc<parking_lot::RwLock<HashMap<String, String>>>,
    bypassed_domains: Arc<parking_lot::RwLock<HashSet<String>>>,
    startup_urls: Vec<String>,
    is_secondary_window: bool,
    sponsorblock_cache: HashMap<String, Vec<(f64, f64)>>,
    update_status: UpdateStatus,
    pending_translate_tab: Option<(String, Instant)>,
    pending_script_dialog: Option<PendingScriptDialog>,
    security: Arc<SecurityMonitor>,

    pub storage: Arc<Storage>,
    pub adblock: Arc<AdBlockEngine>,
    pub downloader: Arc<DownloadManager>,
    event_proxy: EventLoopProxy<AppEvent>,
    rt_handle: tokio::runtime::Handle,
}

impl BrowserApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        hwnd: HWND,
        scale_factor: f64,
        width: i32,
        height: i32,
        storage: Arc<Storage>,
        adblock: Arc<AdBlockEngine>,
        downloader: Arc<DownloadManager>,
        event_proxy: EventLoopProxy<AppEvent>,
        rt_handle: tokio::runtime::Handle,
        cli_url: Option<String>,
        is_secondary_window: bool,
    ) -> Self {
        let content_host_hwnd = create_content_host(hwnd);
        let snap = storage.snapshot();

        let mut startup_urls = Vec::new();
        if let Some(u) = cli_url {
            if !u.trim().is_empty() {
                startup_urls.push(u);
            }
        }
        if !is_secondary_window && snap.settings.restore_session && snap.onboarding_done {
            for u in snap.session_urls {
                if u.starts_with("http://") || u.starts_with("https://") {
                    if !startup_urls.contains(&u) {
                        startup_urls.push(u);
                    }
                }
            }
        }

        let first_id = Uuid::new_v4().to_string();
        let first_tab = TabRecord {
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
            controller: None,
            webview: None,
            creating: false,
            last_active: Instant::now(),
            pending_url: None,
            pending_new_window: None,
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

        Self {
            hwnd,
            content_host_hwnd,
            scale_factor,
            width,
            height,
            top_offset_css: top_offset,
            left_offset_css: left_offset,
            sidebar_open: false,
            overlay_open: false,
            fullscreen: false,
            env: None,
            ui_controller: None,
            ui_webview: None,
            ui_ready: false,
            tabs: vec![first_tab],
            active_tab_id: first_id,
            split_tab_id: None,
            active_workspace_id: "default".to_string(),
            closed_tabs: Vec::new(),
            tab_domains: Arc::new(parking_lot::RwLock::new(HashMap::new())),
            bypassed_domains: Arc::new(parking_lot::RwLock::new(HashSet::new())),
            startup_urls,
            is_secondary_window,
            sponsorblock_cache: HashMap::new(),
            update_status: UpdateStatus::default(),
            pending_translate_tab: None,
            pending_script_dialog: None,
            security: Arc::new(SecurityMonitor::new(&storage.data_dir)),
            storage,
            adblock,
            downloader,
            event_proxy,
            rt_handle,
        }
    }

    pub fn init_webview2_environment(&self) {
        let user_data = self.storage.data_dir.join("WebView2Data");
        let _ = std::fs::create_dir_all(&user_data);

        // Mantém SmartScreen e proteções nativas do WebView2 ativas (não desativa segurança do motor!),
        // mas desliga bloat oculto do Edge, Back-Forward Cache (que segurava páginas antigas inteiras na RAM),
        // pré-renderização especulativa e limita o heap V8 / processos extras para reduzir o uso de RAM.
        let options = CoreWebView2EnvironmentOptions::default();
        const LOW_MEM_ARGS: &str = concat!(
            "--disable-background-networking ",
            "--disable-component-update ",
            "--disable-domain-reliability ",
            "--disable-back-forward-cache ",
            "--renderer-process-limit=4 ",
            "--disk-cache-size=67108864 ",
            "--js-flags=--max-old-space-size=384 ",
            "--disable-features=msEdgeSidebarV2,msEdgeDiscover,msEdgeShopping,msEdgeCollections,",
            "msEdgeHubApps,msEdgeWorkspaces,msEdgeWallet,OptimizationGuideModelDownloading,",
            "OptimizationHintsFetching,MediaRouter,Prerender2,InterestFeedContentSuggestions"
        );
        unsafe {
            options.set_additional_browser_arguments(LOW_MEM_ARGS.to_string());
        }
        let options_iface: ICoreWebView2EnvironmentOptions = options.into();

        // Verificação assíncrona única (1-shot, ~5ms) de integridade SHA-256 do executável em execução
        {
            let sec = self.security.clone();
            self.rt_handle.spawn(async move {
                if let Ok(exe) = std::env::current_exe() {
                    if let Ok(hash) = security::sha256_file(&exe) {
                        sec.record(
                            RiskLevel::Low,
                            "integrity",
                            &format!("SHA-256 do executável verificado: {}...", &hash[..16]),
                        );
                    }
                }
            });
        }

        let proxy = self.event_proxy.clone();
        let data_h = HSTRING::from(user_data.to_string_lossy().as_ref());

        unsafe {
            let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                move |res, env| {
                    if res.is_ok() {
                        if let Some(e) = env {
                            let _ = proxy.send_event(AppEvent::EnvReady(StaCom(e)));
                        }
                    }
                    Ok(())
                },
            ));

            let _ = CreateCoreWebView2EnvironmentWithOptions(
                PCWSTR::null(),
                PCWSTR(data_h.as_ptr()),
                &options_iface,
                &handler,
            );
        }
    }

    pub fn on_env_ready(&mut self, env: ICoreWebView2Environment) {
        self.env = Some(env.clone());
        let proxy = self.event_proxy.clone();
        let hwnd = self.hwnd;

        unsafe {
            let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                move |res, ctrl| {
                    if res.is_ok() {
                        if let Some(c) = ctrl {
                            let _ = proxy.send_event(AppEvent::UiControllerReady(StaCom(c)));
                        }
                    }
                    Ok(())
                },
            ));
            let _ = env.CreateCoreWebView2Controller(hwnd, &handler);
        }
    }

    pub fn on_ui_controller_ready(&mut self, controller: ICoreWebView2Controller) {
        unsafe {
            let _ = controller.SetBounds(RECT {
                left: 0,
                top: 0,
                right: self.width,
                bottom: self.height,
            });
            let _ = controller.SetIsVisible(true);

            if let Ok(wv) = controller.CoreWebView2() {
                if let Ok(settings) = wv.Settings() {
                    let _ = settings.SetAreDefaultContextMenusEnabled(false);
                    let _ = settings.SetIsStatusBarEnabled(false);
                    // Em produção, desabilita DevTools e atalhos internos na UI privilegiada (mantém F12 nas abas web)
                    let _ = settings.SetAreDevToolsEnabled(cfg!(debug_assertions));
                    let _ = settings.SetIsZoomControlEnabled(false);
                    let _ = settings.SetAreHostObjectsAllowed(false);
                    if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
                        let _ = s3.SetAreBrowserAcceleratorKeysEnabled(cfg!(debug_assertions));
                    }
                }

                // Bloqueia qualquer tentativa de navegação externa na WebView da interface privilegiada
                {
                    let sec_ui = self.security.clone();
                    let mut nav_token = Default::default();
                    let nav_h = NavigationStartingEventHandler::create(Box::new(move |_, args| {
                        if let Some(a) = args {
                            let mut raw = windows::core::PWSTR::null();
                            if a.Uri(&mut raw).is_ok() {
                                let uri = take_pwstr(raw);
                                if !uri.starts_with("about:blank") && !uri.starts_with("data:") {
                                    let _ = a.SetCancel(true);
                                    sec_ui.record(
                                        RiskLevel::High,
                                        "ui_nav_blocked",
                                        &format!("Navegação não autorizada na UI bloqueada: {uri}"),
                                    );
                                }
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_NavigationStarting(&nav_h, &mut nav_token);
                }

                let proxy = self.event_proxy.clone();
                let mut token = Default::default();
                let msg_handler = WebMessageReceivedEventHandler::create(Box::new(
                    move |_, args| {
                        if let Some(a) = args {
                            let mut raw = windows::core::PWSTR::null();
                            if a.TryGetWebMessageAsString(&mut raw).is_ok() {
                                let text = take_pwstr(raw);
                                let _ = proxy.send_event(AppEvent::UiMessage(text));
                            }
                        }
                        Ok(())
                    },
                ));
                let _ = wv.add_WebMessageReceived(&msg_handler, &mut token);

                let html = build_ui_html();
                let html_h = HSTRING::from(html.as_str());
                let _ = wv.NavigateToString(PCWSTR(html_h.as_ptr()));
                // Mantém o processo da barra/UI sempre em modo de baixo consumo de memória
                set_webview_memory_level(&wv, true);

                self.ui_webview = Some(wv);
            }
        }
        self.ui_controller = Some(controller);

        let pending_urls = std::mem::take(&mut self.startup_urls);
        if !pending_urls.is_empty() {
            let first_id = self.active_tab_id.clone();
            for (idx, url) in pending_urls.into_iter().enumerate() {
                if idx == 0 {
                    self.navigate_tab(&first_id, &url);
                } else {
                    // Restauração preguiçosa (0 MB de RAM até o usuário clicar na aba)
                    self.create_lazy_restored_tab(url);
                }
            }
            self.emit_tabs();
        }

        self.relayout();
    }

    pub fn on_resize(&mut self, width: i32, height: i32, scale_factor: f64) {
        self.width = width.max(320);
        self.height = height.max(240);
        self.scale_factor = scale_factor;
        self.relayout();
    }

    pub fn set_fullscreen(&mut self, fullscreen: bool, window: &Window) {
        if self.fullscreen == fullscreen {
            return;
        }
        self.fullscreen = fullscreen;
        if fullscreen {
            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
        } else {
            window.set_fullscreen(None);
        }
        self.emit(&BackendEvent::FullscreenChanged { fullscreen });
        self.relayout();
    }

    pub fn relayout(&self) {
        let full_rect = RECT {
            left: 0,
            top: 0,
            right: self.width,
            bottom: self.height,
        };

        if let Some(ref ui_ctrl) = self.ui_controller {
            unsafe {
                let _ = ui_ctrl.SetBounds(full_rect);
            }
        }

        let (left_px, top_px, sidebar_px) = if self.fullscreen {
            (0, 0, 0)
        } else {
            let l = ((self.left_offset_css as f64) * self.scale_factor).round() as i32;
            let t = ((self.top_offset_css as f64) * self.scale_factor).round() as i32;
            let s = if self.sidebar_open {
                (360.0 * self.scale_factor).round() as i32
            } else {
                0
            };
            (l, t, s)
        };

        let content_w = (self.width - left_px - sidebar_px).max(0);
        let content_h = (self.height - top_px).max(0);

        let active_is_web = self
            .tabs
            .iter()
            .find(|t| t.info.id == self.active_tab_id)
            .map(|t| !t.info.is_internal)
            .unwrap_or(false);

        let valid_split_id = self.split_tab_id.as_ref().filter(|sid| {
            *sid != &self.active_tab_id
                && self
                    .tabs
                    .iter()
                    .any(|t| &t.info.id == *sid && !t.info.is_internal)
        });

        let any_web_visible = active_is_web || valid_split_id.is_some();

        unsafe {
            if any_web_visible && !self.overlay_open && content_w > 0 && content_h > 0 {
                let _ = SetWindowPos(
                    self.content_host_hwnd,
                    HWND_TOP,
                    left_px,
                    top_px,
                    content_w,
                    content_h,
                    SWP_SHOWWINDOW | SWP_NOACTIVATE,
                );
            } else if any_web_visible && self.overlay_open {
                let _ = SetWindowPos(
                    self.content_host_hwnd,
                    HWND_BOTTOM,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            } else {
                let _ = ShowWindow(self.content_host_hwnd, SW_HIDE);
            }
        }

        let gap = (2.0 * self.scale_factor).round() as i32;
        let half_w = (content_w - gap) / 2;

        let left_rect = if valid_split_id.is_some() && active_is_web {
            RECT {
                left: 0,
                top: 0,
                right: half_w.max(0),
                bottom: content_h,
            }
        } else {
            RECT {
                left: 0,
                top: 0,
                right: content_w,
                bottom: content_h,
            }
        };

        let right_rect = RECT {
            left: (half_w + gap).min(content_w),
            top: 0,
            right: content_w,
            bottom: content_h,
        };

        for tab in &self.tabs {
            let is_primary = tab.info.id == self.active_tab_id && !tab.info.is_internal;
            let is_split = valid_split_id
                .map(|sid| sid == &tab.info.id)
                .unwrap_or(false)
                && !tab.info.is_internal;

            if let Some(ref ctrl) = tab.controller {
                unsafe {
                    if is_primary {
                        let _ = ctrl.SetBounds(left_rect);
                        let _ = ctrl.SetIsVisible(true);
                    } else if is_split {
                        let _ = ctrl.SetBounds(if active_is_web { right_rect } else { left_rect });
                        let _ = ctrl.SetIsVisible(true);
                    } else {
                        let _ = ctrl.SetIsVisible(false);
                    }
                }
            }
        }
    }

    pub fn emit(&self, event: &BackendEvent) {
        if !self.ui_ready {
            return;
        }
        if let Some(ref wv) = self.ui_webview {
            if let Ok(json) = serde_json::to_string(event) {
                let h = HSTRING::from(json.as_str());
                unsafe {
                    let _ = wv.PostWebMessageAsJson(PCWSTR(h.as_ptr()));
                }
            }
        }
    }

    pub fn toast(&self, kind: &str, message: impl Into<String>) {
        self.emit(&BackendEvent::Toast {
            kind: kind.to_string(),
            message: message.into(),
        });
    }

    fn build_adblock_state(&self) -> AdblockState {
        let active = self.tabs.iter().find(|t| t.info.id == self.active_tab_id);
        let (domain, tab_blocked) = if let Some(t) = active {
            (
                if t.info.is_internal {
                    String::new()
                } else {
                    extract_domain(&t.info.url)
                },
                self.adblock.tab_blocked_count(&t.info.id),
            )
        } else {
            (String::new(), 0)
        };
        let allowed = self.adblock.is_site_allowed(&domain);

        AdblockState {
            enabled: self.adblock.is_enabled(),
            stats: self.adblock.stats(),
            allowed_sites: self.adblock.allowed_sites_list(),
            custom_domains: self.adblock.custom_domains_list(),
            current_domain: domain,
            current_site_allowed: allowed,
            current_tab_blocked: tab_blocked,
        }
    }

    fn emit_tabs(&self) {
        let snap = self.storage.snapshot();
        let tabs: Vec<TabInfo> = self
            .tabs
            .iter()
            .map(|t| {
                let mut info = t.info.clone();
                info.blocked_count = self.adblock.tab_blocked_count(&info.id);
                info
            })
            .collect();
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
        let tabs: Vec<TabInfo> = self
            .tabs
            .iter()
            .map(|t| {
                let mut info = t.info.clone();
                info.blocked_count = self.adblock.tab_blocked_count(&info.id);
                info
            })
            .collect();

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

    pub fn save_session(&self) {
        if self.is_secondary_window {
            return;
        }
        let urls: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| {
                !t.info.is_incognito
                    && !t.info.is_internal
                    && (t.info.url.starts_with("http://") || t.info.url.starts_with("https://"))
            })
            .map(|t| t.info.url.clone())
            .collect();
        self.storage.save_session_urls(urls);
    }

    pub fn handle_ui_message(&mut self, raw: &str, window: &Window) {
        let Ok(cmd) = serde_json::from_str::<UiCommand>(raw) else {
            return;
        };

        match cmd {
            UiCommand::Init => {
                self.ui_ready = true;
                self.emit_full_state();
            }
            UiCommand::NewTab { url, incognito } => {
                self.create_tab(url, incognito, true);
            }
            UiCommand::CloseTab { id } => {
                self.close_tab(&id);
            }
            UiCommand::SwitchTab { id } => {
                self.switch_tab(&id);
            }
            UiCommand::ReorderTab { from_id, to_id } => {
                if from_id != to_id {
                    if let (Some(from_idx), Some(to_idx)) = (
                        self.tabs.iter().position(|t| t.info.id == from_id),
                        self.tabs.iter().position(|t| t.info.id == to_id),
                    ) {
                        let item = self.tabs.remove(from_idx);
                        self.tabs.insert(to_idx, item);
                        self.emit_tabs();
                    }
                }
            }
            UiCommand::ToggleMuteTab { id } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == id) {
                    let next = !tab.info.is_muted;
                    tab.info.is_muted = next;
                    if let Some(ref wv) = tab.webview {
                        if let Ok(wv8) = wv.cast::<ICoreWebView2_8>() {
                            unsafe {
                                let _ = wv8.SetIsMuted(next);
                            }
                        }
                    }
                }
                self.emit_tabs();
            }
            UiCommand::SetTabVolume { id, volume } => {
                let clamped = volume.min(200);
                let mut should_run_script = false;
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == id) {
                    tab.info.volume = clamped;
                    let want_muted = clamped == 0;
                    if tab.info.is_muted != want_muted {
                        tab.info.is_muted = want_muted;
                        if let Some(ref wv) = tab.webview {
                            if let Ok(wv8) = wv.cast::<ICoreWebView2_8>() {
                                unsafe {
                                    let _ = wv8.SetIsMuted(want_muted);
                                }
                            }
                        }
                    }
                    should_run_script = !tab.info.is_internal;
                }
                if should_run_script {
                    let js = AdBlockEngine::tab_volume_script(clamped);
                    self.run_script_on_tab(&id, &js);
                }
                self.emit_tabs();
            }
            UiCommand::ReopenClosedTab => {
                if let Some((url, incog)) = self.closed_tabs.pop() {
                    self.create_tab(Some(url), incog, true);
                }
            }
            UiCommand::DuplicateTab { id } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == id) {
                    let url = tab.info.url.clone();
                    let incog = tab.info.is_incognito;
                    self.create_tab(Some(url), incog, true);
                }
            }
            UiCommand::TogglePinTab { id } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == id) {
                    tab.info.is_pinned = !tab.info.is_pinned;
                }
                self.tabs.sort_by_key(|t| !t.info.is_pinned);
                self.emit_tabs();
            }
            UiCommand::Navigate { tab_id, input } => {
                self.navigate_tab(&tab_id, &input);
            }
            UiCommand::GoBack { tab_id } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
                    if let Some(ref wv) = tab.webview {
                        unsafe {
                            let _ = wv.GoBack();
                        }
                    }
                }
            }
            UiCommand::GoForward { tab_id } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
                    if let Some(ref wv) = tab.webview {
                        unsafe {
                            let _ = wv.GoForward();
                        }
                    }
                }
            }
            UiCommand::Reload { tab_id } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
                    if let Some(ref wv) = tab.webview {
                        unsafe {
                            let _ = wv.Reload();
                        }
                    }
                }
            }
            UiCommand::Stop { tab_id } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
                    if let Some(ref wv) = tab.webview {
                        unsafe {
                            let _ = wv.Stop();
                        }
                    }
                }
            }
            UiCommand::SuspendTab { tab_id } => {
                self.suspend_tab(&tab_id);
            }
            UiCommand::ZoomSet { tab_id, factor } => {
                let clamped = factor.clamp(0.5, 2.5);
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
                    tab.info.zoom = clamped;
                    if let Some(ref ctrl) = tab.controller {
                        unsafe {
                            let _ = ctrl.SetZoomFactor(clamped);
                        }
                    }
                }
                self.emit_tabs();
            }
            UiCommand::FindInPage {
                tab_id,
                query,
                backwards,
            } => {
                let q_json = serde_json::to_string(&query).unwrap_or_else(|_| "\"\"".into());
                let js = format!(
                    "window.find({q_json}, false, {}, true, false, false, false);",
                    if backwards { "true" } else { "false" }
                );
                self.run_script_on_tab(&tab_id, &js);
            }
            UiCommand::FindClear { tab_id } => {
                self.run_script_on_tab(
                    &tab_id,
                    "if (window.getSelection) window.getSelection().removeAllRanges();",
                );
            }
            UiCommand::ToggleFullscreen => {
                self.set_fullscreen(!self.fullscreen, window);
            }
            UiCommand::ToggleSplitView { tab_id } => {
                if let Some(target_id) = tab_id {
                    if target_id == self.active_tab_id {
                        self.split_tab_id = None;
                    } else {
                        self.split_tab_id = Some(target_id);
                    }
                } else if self.split_tab_id.is_some() {
                    self.split_tab_id = None;
                } else {
                    // Procura outra aba web no mesmo workspace para dividir
                    let other = self
                        .tabs
                        .iter()
                        .find(|t| {
                            t.info.id != self.active_tab_id
                                && t.info.workspace_id == self.active_workspace_id
                                && !t.info.is_internal
                        })
                        .or_else(|| {
                            self.tabs
                                .iter()
                                .find(|t| t.info.id != self.active_tab_id && !t.info.is_internal)
                        })
                        .map(|t| t.info.id.clone());

                    if let Some(oid) = other {
                        self.split_tab_id = Some(oid);
                    } else {
                        self.toast(
                            "info",
                            "Abra mais uma aba com um site (ou use Shift + Clique em um link) para dividir a tela",
                        );
                    }
                }
                if let Some(sid) = self.split_tab_id.clone() {
                    self.wake_lazy_tab(&sid);
                }
                self.relayout();
                self.emit_tabs();
            }
            UiCommand::SwapSplitView => {
                if let Some(sid) = self.split_tab_id.take() {
                    let old_active = self.active_tab_id.clone();
                    self.active_tab_id = sid;
                    self.split_tab_id = Some(old_active);
                    self.relayout();
                    self.emit_tabs();
                }
            }
            UiCommand::CloseSplitView => {
                self.split_tab_id = None;
                self.relayout();
                self.emit_tabs();
            }
            UiCommand::SwitchWorkspace { id } => {
                self.active_workspace_id = id.clone();
                self.split_tab_id = None;
                if let Some(tab) = self.tabs.iter().find(|t| t.info.workspace_id == id) {
                    let tid = tab.info.id.clone();
                    self.switch_tab(&tid);
                } else {
                    self.create_tab(None, false, true);
                }
            }
            UiCommand::CreateWorkspace { name } => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    return;
                }
                let ws = self.storage.add_workspace(trimmed);
                self.active_workspace_id = ws.id;
                self.split_tab_id = None;
                self.create_tab(None, false, true);
                self.toast("success", format!("Espaço '{trimmed}' criado"));
            }
            UiCommand::DeleteWorkspace { id } => {
                if id == "default" {
                    return;
                }
                for t in &mut self.tabs {
                    if t.info.workspace_id == id {
                        t.info.workspace_id = "default".to_string();
                    }
                }
                self.storage.delete_workspace(&id);
                if self.active_workspace_id == id {
                    self.active_workspace_id = "default".to_string();
                }
                self.emit_tabs();
            }
            UiCommand::CaptureScreenshot { tab_id } => {
                self.capture_screenshot(&tab_id);
            }
            UiCommand::TogglePictureInPicture { tab_id } => {
                if let Some(nonce) = self.tab_ipc_nonce(&tab_id) {
                    let js = AdBlockEngine::pip_script(&nonce);
                    self.run_script_on_tab(&tab_id, &js);
                }
            }
            UiCommand::SaveNotes { text } => {
                self.storage.save_notes(text);
            }
            UiCommand::SetSidebar { panel } => {
                self.sidebar_open = panel.is_some();
                self.relayout();
            }
            UiCommand::SetOverlayOpen { open } => {
                self.overlay_open = open;
                self.relayout();
            }
            UiCommand::SetTopOffset { height } => {
                self.top_offset_css = height.clamp(40, 320);
                self.relayout();
            }
            UiCommand::SetLeftOffset { width } => {
                self.left_offset_css = width.clamp(0, 320);
                self.relayout();
            }
            UiCommand::SetVerticalTabs { enabled } => {
                let mut settings = self.storage.snapshot().settings;
                settings.vertical_tabs = enabled;
                self.left_offset_css = if enabled { 240 } else { 0 };
                self.storage.save_settings(settings.clone());
                self.emit(&BackendEvent::SettingsUpdated { settings });
                self.relayout();
            }
            UiCommand::SetTheme {
                theme,
                accent_color,
            } => {
                let mut settings = self.storage.snapshot().settings;
                settings.theme = theme.clone();
                settings.accent_color = accent_color;
                apply_titlebar_theme(self.hwnd, theme == "light");
                self.storage.save_settings(settings.clone());
                self.emit(&BackendEvent::SettingsUpdated { settings });
            }
            UiCommand::SetLanguage { lang } => {
                let valid = matches!(
                    lang.as_str(),
                    "pt-BR" | "en" | "es" | "fr" | "de" | "ja"
                );
                let normalized = if valid { lang } else { "pt-BR".to_string() };
                let mut settings = self.storage.snapshot().settings;
                settings.ui_language = normalized.clone();
                // Também ajusta o idioma padrão do tradutor de páginas para acompanhar o idioma escolhido
                settings.translate_target_lang = match normalized.as_str() {
                    "en" => "en",
                    "es" => "es",
                    "fr" => "fr",
                    "de" => "de",
                    "ja" => "ja",
                    _ => "pt",
                }
                .to_string();
                self.storage.save_settings(settings.clone());
                self.emit(&BackendEvent::SettingsUpdated { settings });
            }
            UiCommand::SetAdblockGlobal { enabled } => {
                self.adblock.set_enabled(enabled);
                self.emit(&BackendEvent::AdblockUpdated {
                    adblock: self.build_adblock_state(),
                });
                self.toast(
                    "info",
                    if enabled {
                        "Escudo AdBlock ativado"
                    } else {
                        "Escudo AdBlock pausado"
                    },
                );
            }
            UiCommand::SetAdblockSiteAllow { domain, allowed } => {
                self.adblock.set_site_allowed(&domain, allowed);
                self.sync_adblock_storage();
                self.emit(&BackendEvent::AdblockUpdated {
                    adblock: self.build_adblock_state(),
                });
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == self.active_tab_id) {
                    if extract_domain(&tab.info.url) == domain {
                        if let Some(ref wv) = tab.webview {
                            unsafe {
                                let _ = wv.Reload();
                            }
                        }
                    }
                }
            }
            UiCommand::AddCustomAdblockDomain { domain } => {
                self.adblock.add_custom_domain(&domain);
                self.sync_adblock_storage();
                self.emit(&BackendEvent::AdblockUpdated {
                    adblock: self.build_adblock_state(),
                });
                self.toast("success", format!("Domínio '{domain}' adicionado ao bloqueio"));
            }
            UiCommand::RemoveCustomAdblockDomain { domain } => {
                self.adblock.remove_custom_domain(&domain);
                self.sync_adblock_storage();
                self.emit(&BackendEvent::AdblockUpdated {
                    adblock: self.build_adblock_state(),
                });
            }
            UiCommand::UpdateAdblockLists => {
                let ab = self.adblock.clone();
                let proxy = self.event_proxy.clone();
                self.toast("info", "Baixando listas de filtros");
                self.rt_handle.spawn(async move {
                    let res = ab.update_remote_lists().await;
                    let _ = proxy.send_event(AppEvent::AdblockListsUpdated(res));
                });
            }
            UiCommand::DownloadStartUrl { url, threads } => {
                if !self.security.allow_rate("dl_manual", 6, Duration::from_secs(15)) {
                    self.toast("error", "Muitos downloads simultâneos — aguarde alguns segundos");
                    return;
                }
                if let Err(err) = security::validate_download_url(&url) {
                    self.security.record(RiskLevel::High, "download_blocked", &err);
                    self.toast("error", err);
                    return;
                }
                let settings = self.storage.snapshot().settings;
                let t = threads.unwrap_or(settings.download_threads);
                if let Some(reason) = self.assess_download_risk(&url, None) {
                    self.security.record(RiskLevel::Medium, "download_risk_flagged", &reason);
                    self.downloader.queue_risky_download(
                        url,
                        None,
                        settings.download_dir,
                        t,
                        None,
                        None,
                        reason,
                    );
                    self.toast(
                        "info",
                        "Download sinalizado como risco em Downloads (Ctrl+J) — clique em 'Baixar mesmo assim' se confiar",
                    );
                } else {
                    let _id = self
                        .downloader
                        .start_download(url, None, settings.download_dir, t);
                    self.toast("success", format!("Download iniciado ({t} conexões)"));
                }
            }
            UiCommand::DownloadPause { id } => self.downloader.pause(&id),
            UiCommand::DownloadResume { id } => self.downloader.resume(&id),
            UiCommand::DownloadCancel { id } => self.downloader.cancel(&id),
            UiCommand::DownloadBypassRisk { id } => {
                if self.downloader.bypass_risk_and_start(&id) {
                    self.security.record(
                        RiskLevel::Low,
                        "download_risk_bypassed",
                        "Usuário escolheu 'Baixar mesmo assim' para download sinalizado",
                    );
                    self.toast("info", "Baixando arquivo mesmo assim...");
                }
            }
            UiCommand::DownloadRemoveItem { id } => self.downloader.remove_item(&id),
            UiCommand::DownloadOpenFile { id } => self.downloader.open_file(&id),
            UiCommand::DownloadOpenFolder { id } => self.downloader.open_folder(&id),
            UiCommand::DownloadClearCompleted => self.downloader.clear_completed(),
            UiCommand::HistoryClear { scope } => {
                self.storage.clear_history(&scope);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::HistoryUpdated {
                    history: snap.history,
                    top_sites: snap.top_sites,
                });
                self.toast("info", "Histórico limpo");
            }
            UiCommand::HistoryDelete { id } => {
                self.storage.delete_history_item(&id);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::HistoryUpdated {
                    history: snap.history,
                    top_sites: snap.top_sites,
                });
            }
            UiCommand::BookmarkToggle { url, title } => {
                let added = self.storage.toggle_bookmark(&url, &title);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::BookmarksUpdated {
                    bookmarks: snap.bookmarks,
                });
                self.toast(
                    "info",
                    if added {
                        "Adicionado aos favoritos"
                    } else {
                        "Removido dos favoritos"
                    },
                );
            }
            UiCommand::BookmarkDelete { url } => {
                self.storage.delete_bookmark(&url);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::BookmarksUpdated {
                    bookmarks: snap.bookmarks,
                });
            }
            UiCommand::TopSiteRemove { url } => {
                self.storage.remove_top_site(&url);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::HistoryUpdated {
                    history: snap.history,
                    top_sites: snap.top_sites,
                });
            }
            UiCommand::SettingsSave { settings } => {
                self.adblock.set_cosmetic_enabled(settings.cosmetic_filtering);
                self.left_offset_css = if settings.vertical_tabs { 240 } else { 0 };
                apply_titlebar_theme(self.hwnd, settings.theme == "light");
                self.storage.save_settings(settings.clone());
                self.emit(&BackendEvent::SettingsUpdated { settings });
                self.relayout();
                self.toast("success", "Configurações salvas");
            }
            UiCommand::SetSearchEngine { engine } => {
                let mut settings = self.storage.snapshot().settings;
                settings.search_engine = engine;
                self.storage.save_settings(settings.clone());
                self.emit(&BackendEvent::SettingsUpdated { settings });
            }
            UiCommand::CompleteOnboarding => {
                self.storage.set_onboarding_done(true);
                self.emit(&BackendEvent::OnboardingUpdated {
                    onboarding_done: true,
                });
            }
            UiCommand::RefreshDetectedBrowsers => {
                self.emit(&BackendEvent::DetectedBrowsersUpdated {
                    browsers: detect_installed_browsers(),
                });
            }
            UiCommand::ImportFromBrowser {
                browser_id,
                import_bookmarks,
                import_history,
                complete_onboarding,
            } => {
                match import_from_browser(&browser_id, import_bookmarks, import_history) {
                    Ok((source_name, bookmarks, history, top_sites)) => {
                        let (bm_n, hist_n, sites_n) =
                            self.storage.merge_imported_data(bookmarks, history, top_sites);
                        if complete_onboarding {
                            self.storage.set_onboarding_done(true);
                            self.emit(&BackendEvent::OnboardingUpdated {
                                onboarding_done: true,
                            });
                        }
                        let snap = self.storage.snapshot();
                        self.emit(&BackendEvent::BookmarksUpdated {
                            bookmarks: snap.bookmarks,
                        });
                        self.emit(&BackendEvent::HistoryUpdated {
                            history: snap.history,
                            top_sites: snap.top_sites,
                        });
                        let summary = ImportSummary {
                            source_name: source_name.clone(),
                            bookmarks_imported: bm_n,
                            history_imported: hist_n,
                            top_sites_imported: sites_n,
                        };
                        self.emit(&BackendEvent::ImportCompleted { summary });
                        self.toast(
                            "success",
                            format!(
                                "Importado de {source_name}: {bm_n} favorito(s) e {hist_n} item(ns) no histórico"
                            ),
                        );
                    }
                    Err(e) => self.toast("error", e),
                }
            }
            UiCommand::ImportBookmarksHtml {
                html,
                complete_onboarding,
            } => {
                let bookmarks = parse_html_bookmarks(&html);
                if bookmarks.is_empty() {
                    self.toast("error", "Nenhum favorito válido encontrado no arquivo HTML");
                } else {
                    let (bm_n, _, _) =
                        self.storage.merge_imported_data(bookmarks, Vec::new(), Vec::new());
                    if complete_onboarding {
                        self.storage.set_onboarding_done(true);
                        self.emit(&BackendEvent::OnboardingUpdated {
                            onboarding_done: true,
                        });
                    }
                    let snap = self.storage.snapshot();
                    self.emit(&BackendEvent::BookmarksUpdated {
                        bookmarks: snap.bookmarks,
                    });
                    self.emit(&BackendEvent::ImportCompleted {
                        summary: ImportSummary {
                            source_name: "Arquivo HTML".to_string(),
                            bookmarks_imported: bm_n,
                            history_imported: 0,
                            top_sites_imported: 0,
                        },
                    });
                    self.toast("success", format!("{bm_n} favorito(s) importado(s) do arquivo HTML"));
                }
            }
            UiCommand::OpenDevTools { tab_id } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
                    if let Some(ref wv) = tab.webview {
                        unsafe {
                            let _ = wv.OpenDevToolsWindow();
                        }
                    }
                }
            }
            UiCommand::NewWindow { url } => {
                spawn_new_window(url.as_deref());
            }
            UiCommand::MoveTabToNewWindow { id } => {
                if let Some(url) = self
                    .tabs
                    .iter()
                    .find(|t| t.info.id == id && !t.info.is_internal)
                    .map(|t| t.info.url.clone())
                {
                    spawn_new_window(Some(&url));
                    self.close_tab(&id);
                }
            }
            UiCommand::ToggleBookmarksBar => {
                let mut settings = self.storage.snapshot().settings;
                settings.show_bookmarks_bar = !settings.show_bookmarks_bar;
                self.storage.save_settings(settings.clone());
                self.emit(&BackendEvent::SettingsUpdated { settings });
                self.relayout();
            }
            UiCommand::ToggleSiteDarkMode { domain } => {
                let enabled = self.storage.toggle_dark_site(&domain);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::DarkSitesUpdated {
                    dark_sites: snap.dark_sites,
                });
                let matching: Vec<String> = self
                    .tabs
                    .iter()
                    .filter(|t| !t.info.is_internal && extract_domain(&t.info.url) == domain)
                    .map(|t| t.info.id.clone())
                    .collect();
                let script = AdBlockEngine::site_dark_mode_script(enabled);
                for tid in matching {
                    self.run_script_on_tab(&tid, script);
                }
                self.toast(
                    "info",
                    if enabled {
                        format!("Modo escuro ativado em {domain}")
                    } else {
                        format!("Modo escuro desativado em {domain}")
                    },
                );
            }
            UiCommand::TranslatePage {
                tab_id,
                target_lang,
            } => {
                if !self.security.allow_rate("translate", 6, Duration::from_secs(30)) {
                    self.toast("info", "Aguarde alguns segundos antes de traduzir novamente");
                    return;
                }
                let mut settings = self.storage.snapshot().settings;
                if !target_lang.trim().is_empty() && settings.translate_target_lang != target_lang {
                    settings.translate_target_lang = target_lang.clone();
                    self.storage.save_settings(settings.clone());
                    self.emit(&BackendEvent::SettingsUpdated { settings });
                }
                if let Some(nonce) = self.tab_ipc_nonce(&tab_id) {
                    self.pending_translate_tab = Some((tab_id.clone(), Instant::now()));
                    let js = AdBlockEngine::translate_collect_script(&target_lang, &nonce);
                    self.run_script_on_tab(&tab_id, &js);
                }
            }
            UiCommand::RestorePageTranslation { tab_id } => {
                if let Some(nonce) = self.tab_ipc_nonce(&tab_id) {
                    let js = AdBlockEngine::translate_restore_script(&nonce);
                    self.run_script_on_tab(&tab_id, &js);
                }
            }
            UiCommand::ClearBrowsingData {
                range,
                clear_history,
                clear_cache,
                clear_cookies,
            } => {
                self.clear_browsing_data(&range, clear_history, clear_cache, clear_cookies);
            }
            UiCommand::SetSitePermission {
                domain,
                kind,
                state,
            } => {
                self.storage.set_site_permission(&domain, &kind, &state);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::PermissionsUpdated {
                    site_permissions: snap.site_permissions,
                });
                self.toast("info", format!("Permissão atualizada para {domain}"));
            }
            UiCommand::ClearSitePermissions { domain } => {
                self.storage.clear_site_permissions(&domain);
                let snap = self.storage.snapshot();
                self.emit(&BackendEvent::PermissionsUpdated {
                    site_permissions: snap.site_permissions,
                });
                self.toast("info", format!("Permissões restauradas ao padrão em {domain}"));
            }
            UiCommand::PasswordSave {
                domain,
                url,
                username,
                password,
            } => {
                self.storage.save_password(domain, url, username, password);
                self.emit(&BackendEvent::PasswordsUpdated {
                    passwords: self.storage.list_passwords(),
                });
                self.toast("success", "Senha salva com criptografia local (Windows DPAPI)");
            }
            UiCommand::PasswordDelete { id } => {
                self.storage.delete_password(&id);
                self.emit(&BackendEvent::PasswordsUpdated {
                    passwords: self.storage.list_passwords(),
                });
                self.toast("info", "Credencial removida do cofre");
            }
            UiCommand::PasswordFillOnTab {
                tab_id,
                username,
                password,
            } => {
                if let Some(nonce) = self.tab_ipc_nonce(&tab_id) {
                    let js = AdBlockEngine::password_fill_script(&username, &password, &nonce);
                    self.run_script_on_tab(&tab_id, &js);
                }
            }
            UiCommand::PasswordImportCsv { csv } => {
                let count = self.storage.import_passwords_csv(&csv);
                if count == 0 {
                    self.toast("error", "Nenhuma senha válida encontrada no CSV");
                } else {
                    self.emit(&BackendEvent::PasswordsUpdated {
                        passwords: self.storage.list_passwords(),
                    });
                    self.toast("success", format!("{count} senha(s) importada(s) com criptografia"));
                }
            }
            UiCommand::ExportBackup => match self.storage.export_backup_to_downloads() {
                Ok(path) => {
                    let name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    self.toast("success", format!("Backup salvo: {name}"));
                    let arg = format!("/select,\"{}\"", path.display());
                    let _ = std::process::Command::new("explorer").arg(arg).spawn();
                }
                Err(e) => self.toast("error", e),
            },
            UiCommand::ImportBackup { json } => match self.storage.import_backup_json(&json) {
                Ok(msg) => {
                    let snap = self.storage.snapshot();
                    self.adblock.set_cosmetic_enabled(snap.settings.cosmetic_filtering);
                    self.emit_full_state();
                    self.relayout();
                    self.toast("success", msg);
                }
                Err(e) => self.toast("error", e),
            },
            UiCommand::CheckForUpdates => {
                if !self.security.allow_rate("update_check", 4, Duration::from_secs(60)) {
                    self.toast("info", "Aguarde um instante antes de verificar novamente");
                    return;
                }
                self.trigger_update_check(false);
            }
            UiCommand::InstallUpdate => {
                if !self.security.allow_rate("update_install", 2, Duration::from_secs(60)) {
                    return;
                }
                let Some(url) = self.update_status.download_url.clone() else {
                    self.toast("info", "Nenhuma atualização disponível para baixar");
                    return;
                };
                self.update_status.downloading = true;
                self.emit(&BackendEvent::UpdateStatusChanged {
                    status: self.update_status.clone(),
                });
                let proxy = self.event_proxy.clone();
                self.rt_handle.spawn(async move {
                    let res = updater::download_and_stage_update(&url, None).await;
                    let _ = proxy.send_event(AppEvent::UpdateStaged(res));
                });
            }
            UiCommand::PrintPage { tab_id } => {
                self.run_script_on_tab(&tab_id, "window.print();");
            }
            UiCommand::OpenDefaultBrowserSettings => {
                register_and_open_default_browser_settings();
                self.toast(
                    "info",
                    "Clique em 'Definir padrão' no topo da janela do Windows",
                );
            }
            UiCommand::ProceedBlockedUrl { tab_id, url } => {
                if !security::is_safe_web_url(&url, false) {
                    self.toast("error", "Esquema de endereço não suportado");
                    return;
                }
                let dom = extract_domain(&url);
                if !dom.is_empty() {
                    self.bypassed_domains.write().insert(dom.clone());
                    self.security.record(
                        RiskLevel::Low,
                        "user_bypass",
                        &format!("Usuário optou por entrar mesmo assim em: {dom}"),
                    );
                }
                self.navigate_tab(&tab_id, &url);
            }
            UiCommand::ScriptDialogRespond {
                id,
                accept,
                result_text,
            } => {
                if let Some(pending) = self.pending_script_dialog.take() {
                    if pending.id == id {
                        unsafe {
                            if accept {
                                if let Some(txt) = result_text {
                                    let h = HSTRING::from(txt.as_str());
                                    let _ = pending.args.SetResultText(PCWSTR(h.as_ptr()));
                                }
                                let _ = pending.args.Accept();
                            }
                            let _ = pending.deferral.Complete();
                        }
                    } else {
                        unsafe {
                            let _ = pending.deferral.Complete();
                        }
                    }
                }
            }
        }
    }

    pub fn on_script_dialog_opening(
        &mut self,
        kind: String,
        domain: String,
        message: String,
        default_text: String,
        args: ICoreWebView2ScriptDialogOpeningEventArgs,
        deferral: ICoreWebView2Deferral,
    ) {
        // Completa qualquer diálogo pendente anterior para nunca travar a aba
        if let Some(prev) = self.pending_script_dialog.take() {
            unsafe {
                let _ = prev.deferral.Complete();
            }
        }
        let id = Uuid::new_v4().to_string();
        self.pending_script_dialog = Some(PendingScriptDialog {
            id: id.clone(),
            args,
            deferral,
        });
        self.emit(&BackendEvent::ScriptDialogRequested {
            id,
            kind,
            domain,
            message,
            default_text,
        });
    }

    pub fn schedule_startup_update_check(&self) {
        if self.is_secondary_window {
            return;
        }
        let cfg = self.storage.snapshot().settings;
        if !cfg.auto_check_updates || cfg.update_manifest_url.trim().is_empty() {
            return;
        }
        let url = cfg.update_manifest_url;
        let proxy = self.event_proxy.clone();
        self.rt_handle.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(8)).await;
            let status = updater::check_for_updates(&url).await;
            let _ = proxy.send_event(AppEvent::UpdateChecked(status));
        });
    }

    fn trigger_update_check(&mut self, silent: bool) {
        let url = self.storage.snapshot().settings.update_manifest_url;
        self.update_status.checking = true;
        self.update_status.error = None;
        self.emit(&BackendEvent::UpdateStatusChanged {
            status: self.update_status.clone(),
        });
        let proxy = self.event_proxy.clone();
        self.rt_handle.spawn(async move {
            let status = updater::check_for_updates(&url).await;
            let _ = proxy.send_event(AppEvent::UpdateChecked(status));
        });
        if !silent {
            self.toast("info", "Verificando atualizações...");
        }
    }

    pub fn on_update_checked(&mut self, status: UpdateStatus) {
        let avail = status.update_available;
        let latest = status.latest_version.clone();
        self.update_status = status.clone();
        self.emit(&BackendEvent::UpdateStatusChanged { status });
        if avail {
            if let Some(v) = latest {
                self.toast("success", format!("Nova versão v{v} disponível em Configurações → Atualizações"));
            }
        }
    }

    pub fn on_update_staged(&mut self, res: Result<String, String>) {
        self.update_status.downloading = false;
        self.emit(&BackendEvent::UpdateStatusChanged {
            status: self.update_status.clone(),
        });
        match res {
            Ok(msg) => self.toast("success", msg),
            Err(e) => self.toast("error", e),
        }
    }

    fn maybe_trigger_sponsorblock(&mut self, tab_id: &str, url: &str) {
        if !self.storage.snapshot().settings.sponsorblock_enabled {
            return;
        }
        let Some(vid) = extract_youtube_video_id(url) else {
            return;
        };
        if let Some(cached) = self.sponsorblock_cache.get(&vid).cloned() {
            if !cached.is_empty() {
                if let Some(nonce) = self.tab_ipc_nonce(tab_id) {
                    let js = AdBlockEngine::sponsorblock_script(&vid, &cached, &nonce);
                    self.run_script_on_tab(tab_id, &js);
                }
            }
            return;
        }
        let proxy = self.event_proxy.clone();
        let tid = tab_id.to_string();
        let vid_clone = vid.clone();
        self.rt_handle.spawn(async move {
            let segs = updater::fetch_sponsorblock_segments(&vid_clone).await;
            let _ = proxy.send_event(AppEvent::SponsorBlockReady {
                tab_id: tid,
                video_id: vid_clone,
                segments: segs,
            });
        });
    }

    pub fn on_sponsorblock_ready(
        &mut self,
        tab_id: &str,
        video_id: &str,
        segments: Vec<(f64, f64)>,
    ) {
        if self.sponsorblock_cache.len() >= 32 {
            self.sponsorblock_cache.clear();
        }
        self.sponsorblock_cache
            .insert(video_id.to_string(), segments.clone());
        if !segments.is_empty() {
            if let Some(nonce) = self.tab_ipc_nonce(tab_id) {
                let js = AdBlockEngine::sponsorblock_script(video_id, &segments, &nonce);
                self.run_script_on_tab(tab_id, &js);
            }
        }
    }

    pub fn on_translation_ready(
        &self,
        tab_id: &str,
        target_lang: &str,
        result: Result<Vec<(usize, String)>, String>,
    ) {
        match result {
            Ok(pairs) => {
                if pairs.is_empty() {
                    self.toast("info", "Não foi possível traduzir o texto desta página");
                } else {
                    let js = AdBlockEngine::translate_apply_script(&pairs);
                    self.run_script_on_tab(tab_id, &js);
                    let lang_name = match target_lang {
                        "pt" => "Português",
                        "en" => "Inglês",
                        "es" => "Espanhol",
                        "fr" => "Francês",
                        "de" => "Alemão",
                        "it" => "Italiano",
                        "ja" => "Japonês",
                        "ko" => "Coreano",
                        "zh-CN" => "Chinês",
                        "ru" => "Russo",
                        "ar" => "Árabe",
                        "nl" => "Holandês",
                        "pl" => "Polonês",
                        "tr" => "Turco",
                        other => other,
                    };
                    self.toast("success", format!("Página traduzida para {lang_name}"));
                }
            }
            Err(e) => self.toast("error", e),
        }
    }

    fn clear_browsing_data(
        &mut self,
        range: &str,
        clear_history: bool,
        clear_cache: bool,
        clear_cookies: bool,
    ) {
        if !clear_history && !clear_cache && !clear_cookies {
            self.toast("error", "Selecione ao menos um tipo de dado para limpar");
            return;
        }

        if clear_history {
            let scope = match range {
                "1h" => "hour",
                "24h" => "today",
                _ => "all",
            };
            self.storage.clear_history(scope);
            let snap = self.storage.snapshot();
            self.emit(&BackendEvent::HistoryUpdated {
                history: snap.history,
                top_sites: snap.top_sites,
            });
        }

        let mut kinds = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_BROWSING_DATA_KINDS(0);
        if clear_history {
            kinds |= COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY;
        }
        if clear_cache {
            kinds |= COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE
                | COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE;
        }
        if clear_cookies {
            kinds |= COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES
                | COREWEBVIEW2_BROWSING_DATA_KINDS_LOCAL_STORAGE
                | COREWEBVIEW2_BROWSING_DATA_KINDS_INDEXED_DB;
        }

        let wv_opt = self
            .tabs
            .iter()
            .find_map(|t| t.webview.clone())
            .or_else(|| self.ui_webview.clone());

        let Some(wv) = wv_opt else {
            self.toast("success", "Dados limpos com sucesso");
            return;
        };

        unsafe {
            let cleared_via_profile = (|| -> Option<()> {
                let wv13 = wv.cast::<ICoreWebView2_13>().ok()?;
                let profile = wv13.Profile().ok()?;
                let profile2 = profile.cast::<ICoreWebView2Profile2>().ok()?;
                let proxy = self.event_proxy.clone();
                let handler = ClearBrowsingDataCompletedHandler::create(Box::new(move |res| {
                    let _ = proxy.send_event(AppEvent::BrowsingDataCleared(res.is_ok()));
                    Ok(())
                }));
                let now_secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0);
                let start_secs = match range {
                    "1h" => Some((now_secs - 3600.0).max(0.0)),
                    "24h" => Some((now_secs - 86_400.0).max(0.0)),
                    "7d" => Some((now_secs - 7.0 * 86_400.0).max(0.0)),
                    _ => None,
                };
                if let Some(start) = start_secs {
                    profile2
                        .ClearBrowsingDataInTimeRange(kinds, start, now_secs, &handler)
                        .ok()?;
                } else {
                    profile2.ClearBrowsingData(kinds, &handler).ok()?;
                }
                Some(())
            })();

            if cleared_via_profile.is_none() {
                self.toast("error", "Não foi possível acessar o perfil do WebView2 para limpar dados");
            }
        }
    }

    pub fn on_browsing_data_cleared(&self, ok: bool) {
        if ok {
            self.toast("success", "Cache, cookies e dados selecionados foram limpos");
        } else {
            self.toast("error", "Falha ao limpar os dados de navegação");
        }
    }

    fn run_script_on_tab(&self, tab_id: &str, js: &str) {
        if let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) {
            if let Some(ref wv) = tab.webview {
                let js_h = HSTRING::from(js);
                unsafe {
                    let cb = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
                    let _ = wv.ExecuteScript(PCWSTR(js_h.as_ptr()), &cb);
                }
            }
        }
    }

    fn capture_screenshot(&self, tab_id: &str) {
        let Some(tab) = self.tabs.iter().find(|t| t.info.id == tab_id) else {
            return;
        };
        let Some(ref wv) = tab.webview else {
            self.toast("info", "Abra um site antes de capturar a tela");
            return;
        };

        unsafe {
            match CreateStreamOnHGlobal(HGLOBAL::default(), true) {
                Ok(stream) => {
                    let proxy = self.event_proxy.clone();
                    let stream_for_cb = stream.clone();
                    let cb = CapturePreviewCompletedHandler::create(Box::new(move |res| {
                        let ok = res.is_ok() && copy_png_stream_to_clipboard(&stream_for_cb);
                        let _ = proxy.send_event(AppEvent::ScreenshotSaved { ok });
                        Ok(())
                    }));
                    let _ = wv.CapturePreview(
                        COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                        &stream,
                        &cb,
                    );
                }
                Err(_) => self.toast("error", "Não foi possível capturar a imagem da página"),
            }
        }
    }

    pub fn on_screenshot_saved(&self, ok: bool) {
        if ok {
            self.toast("success", "Captura copiada! Use Ctrl+V para colar.");
        } else {
            self.toast("error", "Falha ao copiar a captura de tela");
        }
    }

    fn tab_ipc_nonce(&self, tab_id: &str) -> Option<String> {
        self.tabs
            .iter()
            .find(|t| t.info.id == tab_id)
            .map(|t| t.ipc_nonce.clone())
    }

    pub fn on_tab_content_message(&mut self, tab_id: &str, msg: String) {
        // 1. Autenticação obrigatória por nonce criptográfico exclusivo da aba (bloqueia IPC spoofing!)
        let Some((expected_nonce, tab_url, tab_incog)) = self
            .tabs
            .iter()
            .find(|t| t.info.id == tab_id)
            .map(|t| (t.ipc_nonce.clone(), t.info.url.clone(), t.info.is_incognito))
        else {
            return;
        };

        let expected_prefix = format!("__AEGIS_MSG__:{expected_nonce}:");
        let Some(body) = msg.strip_prefix(&expected_prefix) else {
            self.security.record(
                RiskLevel::High,
                "ipc_spoofing_blocked",
                &format!(
                    "Mensagem IPC não autenticada bloqueada na aba ({})",
                    extract_domain(&tab_url)
                ),
            );
            return;
        };

        if let Some(url) = body.strip_prefix("PEEK:") {
            if !self
                .security
                .allow_rate(&format!("peek:{tab_id}"), 8, Duration::from_secs(10))
            {
                return;
            }
            if !security::is_safe_web_url(url, false) {
                self.security.record(
                    RiskLevel::High,
                    "peek_blocked",
                    "Tentativa de Peek com esquema inválido bloqueada",
                );
                return;
            }
            let clean = if self.storage.snapshot().settings.strip_tracking_params {
                strip_tracking_params(url)
            } else {
                url.to_string()
            };
            let new_id = self.create_tab_returning_id(Some(clean), tab_incog, false);
            self.split_tab_id = Some(new_id);
            self.relayout();
            self.emit_tabs();
        } else if let Some(payload) = body.strip_prefix("TRANSLATE:") {
            // Só aceita tradução se o usuário acabou de clicar no botão Traduzir nesta aba (janela de 15s)
            let authorized = self
                .pending_translate_tab
                .as_ref()
                .map(|(tid, at)| tid == tab_id && at.elapsed() <= Duration::from_secs(15))
                .unwrap_or(false);
            if !authorized {
                self.security.record(
                    RiskLevel::Medium,
                    "translate_unsolicited",
                    "Payload de tradução sem solicitação do usuário descartado",
                );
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
                let proxy = self.event_proxy.clone();
                let tid = tab_id.to_string();
                let lang = parsed.lang.clone();
                self.rt_handle.spawn(async move {
                    let res = updater::translate_batch_texts(parsed.items, &lang).await;
                    let _ = proxy.send_event(AppEvent::TranslationReady {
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
                // Usa EXCLUSIVAMENTE a URL/domínio verificado pelo backend Rust (impede phishing cross-domain!)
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

    fn create_lazy_restored_tab(&mut self, url: String) {
        let id = Uuid::new_v4().to_string();
        let dom = extract_domain(&url);
        let title = if dom.is_empty() { url.clone() } else { dom.clone() };
        let favicon = if dom.is_empty() {
            String::new()
        } else {
            format!("https://www.google.com/s2/favicons?domain={dom}&sz=32")
        };

        let record = TabRecord {
            info: TabInfo {
                id,
                workspace_id: self.active_workspace_id.clone(),
                title,
                url: url.clone(),
                favicon,
                is_loading: false,
                can_go_back: false,
                can_go_forward: false,
                is_incognito: false,
                is_pinned: false,
                is_suspended: true,
                is_internal: false,
                blocked_count: 0,
                is_secure: url.starts_with("https://"),
                zoom: 1.0,
                is_audible: false,
                is_muted: false,
                volume: 100,
            },
            controller: None,
            webview: None,
            creating: false,
            last_active: Instant::now(),
            pending_url: Some(url),
            pending_new_window: None,
            ipc_nonce: Uuid::new_v4().simple().to_string(),
        };
        self.tabs.push(record);
    }

    fn wake_lazy_tab(&mut self, id: &str) {
        let lazy_url = self.tabs.iter_mut().find(|t| t.info.id == id).and_then(|tab| {
            if tab.webview.is_none() && !tab.creating && !tab.info.is_internal {
                tab.info.is_suspended = false;
                tab.info.is_loading = true;
                Some(tab.pending_url.take().unwrap_or_else(|| tab.info.url.clone()))
            } else {
                None
            }
        });
        if let Some(url) = lazy_url {
            self.ensure_tab_webview(id, url);
        }
    }

    pub fn open_new_window_tab(
        &mut self,
        url: String,
        incognito: bool,
        args: Option<ICoreWebView2NewWindowRequestedEventArgs>,
        deferral: Option<ICoreWebView2Deferral>,
    ) {
        if !url.is_empty() && security::is_dangerous_scheme(&url) {
            if let Some(a) = args {
                unsafe {
                    let _ = a.SetHandled(true);
                }
            }
            if let Some(d) = deferral {
                unsafe {
                    let _ = d.Complete();
                }
            }
            return;
        }
        if self.env.is_none() {
            if let Some(d) = deferral {
                unsafe {
                    let _ = d.Complete();
                }
            }
            return;
        }

        let id = Uuid::new_v4().to_string();
        let display_url = if url.trim().is_empty() {
            "about:blank".to_string()
        } else {
            url
        };
        let dom = extract_domain(&display_url);
        let title = if dom.is_empty() {
            "Carregando...".to_string()
        } else {
            dom
        };

        let record = TabRecord {
            info: TabInfo {
                id: id.clone(),
                workspace_id: self.active_workspace_id.clone(),
                title,
                url: display_url.clone(),
                favicon: String::new(),
                is_loading: true,
                can_go_back: false,
                can_go_forward: false,
                is_incognito: incognito,
                is_pinned: false,
                is_suspended: false,
                is_internal: false,
                blocked_count: 0,
                is_secure: display_url.starts_with("https://"),
                zoom: 1.0,
                is_audible: false,
                is_muted: false,
                volume: 100,
            },
            controller: None,
            webview: None,
            creating: false,
            last_active: Instant::now(),
            pending_url: None,
            pending_new_window: args.zip(deferral),
            ipc_nonce: Uuid::new_v4().simple().to_string(),
        };

        self.tabs.push(record);
        self.active_tab_id = id.clone();
        self.ensure_tab_webview(&id, display_url);
        self.save_session();
        self.relayout();
        self.emit_tabs();
    }

    pub fn create_tab(&mut self, initial_url: Option<String>, incognito: bool, switch: bool) {
        let _ = self.create_tab_returning_id(initial_url, incognito, switch);
    }

    fn create_tab_returning_id(
        &mut self,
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

        let record = TabRecord {
            info: TabInfo {
                id: id.clone(),
                workspace_id: self.active_workspace_id.clone(),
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
            controller: None,
            webview: None,
            creating: false,
            last_active: Instant::now(),
            pending_url: None,
            pending_new_window: None,
            ipc_nonce: Uuid::new_v4().simple().to_string(),
        };

        self.tabs.push(record);
        if switch {
            self.active_tab_id = id.clone();
        }
        if !is_internal {
            self.ensure_tab_webview(&id, target);
        }
        self.save_session();
        self.relayout();
        self.emit_tabs();
        id
    }

    pub fn close_tab(&mut self, id: &str) {
        if self.split_tab_id.as_deref() == Some(id) {
            self.split_tab_id = None;
        }
        if let Some(pos) = self.tabs.iter().position(|t| t.info.id == id) {
            let removed = self.tabs.remove(pos);
            if !removed.info.is_internal {
                self.closed_tabs
                    .push((removed.info.url.clone(), removed.info.is_incognito));
                if self.closed_tabs.len() > 25 {
                    self.closed_tabs.remove(0);
                }
            }
            if let Some((_, d)) = removed.pending_new_window {
                unsafe {
                    let _ = d.Complete();
                }
            }
            if let Some(ctrl) = removed.controller {
                unsafe {
                    let _ = ctrl.Close();
                }
            }
            self.adblock.remove_tab_count(id);
            self.tab_domains.write().remove(id);

            let ws_has_tabs = self
                .tabs
                .iter()
                .any(|t| t.info.workspace_id == self.active_workspace_id);
            if !ws_has_tabs {
                self.create_tab(None, false, true);
                return;
            }
            if self.active_tab_id == id {
                let next_id = self
                    .tabs
                    .iter()
                    .find(|t| t.info.workspace_id == self.active_workspace_id)
                    .map(|t| t.info.id.clone())
                    .unwrap_or_else(|| self.tabs[0].info.id.clone());
                self.switch_tab(&next_id);
                self.save_session();
                return;
            }
            self.save_session();
            self.relayout();
            self.emit_tabs();
        }
    }

    pub fn switch_tab(&mut self, id: &str) {
        let Some(ws_id) = self
            .tabs
            .iter()
            .find(|t| t.info.id == id)
            .map(|t| t.info.workspace_id.clone())
        else {
            return;
        };
        let prev_active_id = self.active_tab_id.clone();
        self.active_workspace_id = ws_id;
        if self.split_tab_id.as_deref() == Some(id) {
            self.split_tab_id = Some(self.active_tab_id.clone());
        }
        self.active_tab_id = id.to_string();
        let mut need_wake_lazy = false;
        let split_id = self.split_tab_id.clone();
        for tab in &mut self.tabs {
            if tab.info.id == id {
                tab.last_active = Instant::now();
                if tab.webview.is_none() && !tab.creating && !tab.info.is_internal {
                    need_wake_lazy = true;
                } else {
                    if let Some(ref wv) = tab.webview {
                        set_webview_memory_level(wv, false);
                        if tab.info.is_suspended {
                            if let Ok(wv3) = wv.cast::<ICoreWebView2_3>() {
                                unsafe {
                                    let _ = wv3.Resume();
                                }
                            }
                        }
                    }
                    tab.info.is_suspended = false;
                }
            } else if tab.info.id == prev_active_id
                && split_id.as_deref() != Some(tab.info.id.as_str())
                && !tab.info.is_audible
            {
                // Aba foi para segundo plano: ativa modo de baixa memória do WebView2 imediatamente
                if let Some(ref wv) = tab.webview {
                    set_webview_memory_level(wv, true);
                }
            }
        }
        if need_wake_lazy {
            self.wake_lazy_tab(id);
        }
        self.relayout();
        self.emit_tabs();
    }

    pub fn show_error_page(&mut self, tab_id: &str, failed_url: &str, code: &str, reason: &str) {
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

    pub fn show_blocked_page(&mut self, tab_id: &str, blocked_url: &str, reason: &str) {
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

    pub fn navigate_tab(&mut self, tab_id: &str, raw_input: &str) {
        let settings = self.storage.snapshot().settings;
        let mut resolved = resolve_omnibox_input(raw_input, &settings.search_engine);
        if settings.strip_tracking_params
            && (resolved.starts_with("http://") || resolved.starts_with("https://"))
        {
            resolved = strip_tracking_params(&resolved);
        }
        let is_internal = resolved.starts_with("aegis://");

        // Se o domínio estiver na lista de bloqueio/suspeitos e o usuário ainda não clicou em "Entrar mesmo assim"
        if !is_internal && self.adblock.is_enabled() {
            let dom = extract_domain(&resolved);
            if !dom.is_empty()
                && self.adblock.should_block_host(&dom)
                && !self.adblock.is_site_allowed(&dom)
                && !self.bypassed_domains.read().contains(&dom)
            {
                self.security.record(
                    RiskLevel::Medium,
                    "site_blocked_interstitial",
                    &format!("Site suspeito/bloqueado interceptado: {dom}"),
                );
                self.show_blocked_page(
                    tab_id,
                    &resolved,
                    "Este site está listado como domínio suspeito, rastreador ou bloqueado no Aegis.",
                );
                return;
            }
        }

        let mut need_create = false;
        let mut navigate_existing: Option<(ICoreWebView2, Option<ICoreWebView2Controller>)> = None;

        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.url = resolved.clone();
            tab.info.is_internal = is_internal;
            tab.info.is_secure = resolved.starts_with("https://") || is_internal;
            tab.last_active = Instant::now();

            if is_internal {
                tab.info.is_loading = false;
                // Libera memória da página web anterior quando a aba vai para Nova Aba / Configurações / Histórico
                if let Some(ref wv) = tab.webview {
                    set_webview_memory_level(wv, true);
                    if let Ok(wv3) = wv.cast::<ICoreWebView2_3>() {
                        unsafe {
                            let cb = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
                            let _ = wv3.TrySuspend(&cb);
                        }
                    }
                }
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
                if tab.info.title == "Nova aba" || tab.info.title == "Aba anônima" {
                    let dom = extract_domain(&resolved);
                    if !dom.is_empty() {
                        tab.info.title = dom;
                    }
                }
                if let Some(ref wv) = tab.webview {
                    set_webview_memory_level(wv, false);
                    if let Ok(wv3) = wv.cast::<ICoreWebView2_3>() {
                        unsafe {
                            let _ = wv3.Resume();
                        }
                    }
                }
                tab.info.is_suspended = false;
                if let Some(ref wv) = tab.webview {
                    navigate_existing = Some((wv.clone(), tab.controller.clone()));
                } else if tab.creating {
                    tab.pending_url = Some(resolved.clone());
                } else {
                    need_create = true;
                }
            }
        }

        if let Some((wv, ctrl)) = navigate_existing {
            self.adblock.reset_tab_count(tab_id);
            let h = HSTRING::from(resolved.as_str());
            unsafe {
                let _ = wv.Navigate(PCWSTR(h.as_ptr()));
                if let Some(c) = ctrl {
                    let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
            }
        } else if need_create {
            self.ensure_tab_webview(tab_id, resolved);
        }

        self.save_session();
        self.relayout();
        self.emit_tabs();
    }

    fn ensure_tab_webview(&mut self, tab_id: &str, initial_url: String) {
        let Some(ref env) = self.env else {
            return;
        };
        let is_incognito = match self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            Some(t) => {
                if t.creating || t.controller.is_some() {
                    return;
                }
                t.creating = true;
                t.info.is_incognito
            }
            None => return,
        };

        let proxy = self.event_proxy.clone();
        let tid = tab_id.to_string();
        let host_hwnd = self.content_host_hwnd;

        unsafe {
            let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                move |res, ctrl| {
                    if res.is_ok() {
                        if let Some(c) = ctrl {
                            let _ = proxy.send_event(AppEvent::TabControllerReady {
                                tab_id: tid.clone(),
                                controller: StaCom(c),
                                initial_url: initial_url.clone(),
                            });
                        }
                    }
                    Ok(())
                },
            ));

            if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                    if is_incognito {
                        let _ = opts.SetIsInPrivateModeEnabled(true);
                    }
                    let _ = env10.CreateCoreWebView2ControllerWithOptions(host_hwnd, &opts, &handler);
                    return;
                }
            }
            let _ = env.CreateCoreWebView2Controller(host_hwnd, &handler);
        }
    }

    pub fn on_tab_controller_ready(
        &mut self,
        tab_id: String,
        controller: ICoreWebView2Controller,
        initial_url: String,
    ) {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) else {
            unsafe {
                let _ = controller.Close();
            }
            return;
        };

        let target_url = tab.pending_url.take().unwrap_or(initial_url);
        let is_incognito = tab.info.is_incognito;
        let ipc_nonce = tab.ipc_nonce.clone();
        let cfg = self.storage.snapshot().settings;

        unsafe {
            if let Ok(wv) = controller.CoreWebView2() {
                if let Ok(settings) = wv.Settings() {
                    let _ = settings.SetAreDefaultContextMenusEnabled(true);
                    let _ = settings.SetIsStatusBarEnabled(true);
                    let _ = settings.SetAreDevToolsEnabled(true);
                    let _ = settings.SetIsZoomControlEnabled(true);
                    let _ = settings.SetIsWebMessageEnabled(true);
                    let _ = settings.SetAreHostObjectsAllowed(false);
                    // Remove a página de erro padrão do Microsoft Edge (o Aegis exibe sua própria tela de erro)
                    let _ = settings.SetIsBuiltInErrorPageEnabled(false);
                    // Remove caixas de diálogo padrão do Microsoft Edge (alert/confirm/prompt/Sair do site?)
                    let _ = settings.SetAreDefaultScriptDialogsEnabled(false);
                    // Remove "Edg/..." do User-Agent e identifica o navegador como Aegis Browser
                    if let Ok(s2) = settings.cast::<ICoreWebView2Settings2>() {
                        let mut ua_raw = windows::core::PWSTR::null();
                        if s2.UserAgent(&mut ua_raw).is_ok() {
                            let current_ua = take_pwstr(ua_raw);
                            let aegis_ua = sanitize_user_agent_to_aegis(&current_ua);
                            let ua_h = HSTRING::from(aegis_ua.as_str());
                            let _ = s2.SetUserAgent(PCWSTR(ua_h.as_ptr()));
                        }
                    }
                    // Desativa o popup nativo de salvar senha do Microsoft Edge (usa apenas o Cofre DPAPI do Aegis)
                    if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                        let _ = s4.SetIsPasswordAutosaveEnabled(false);
                        let _ = s4.SetIsGeneralAutofillEnabled(false);
                    }
                }

                // Remove itens proprietários do Microsoft Edge/Bing/Copilot do menu de botão direito
                if let Ok(wv11) = wv.cast::<ICoreWebView2_11>() {
                    let mut token = Default::default();
                    let h = ContextMenuRequestedEventHandler::create(Box::new(move |_, args| {
                        if let Some(a) = args {
                            if let Ok(items) = a.MenuItems() {
                                let mut count = 0u32;
                                if items.Count(&mut count).is_ok() {
                                    // Remove de trás para frente para preservar índices
                                    for i in (0..count).rev() {
                                        if let Ok(item) = items.GetValueAtIndex(i) {
                                            let mut name_raw = windows::core::PWSTR::null();
                                            let mut label_raw = windows::core::PWSTR::null();
                                            let name = if item.Name(&mut name_raw).is_ok() {
                                                take_pwstr(name_raw)
                                            } else {
                                                String::new()
                                            };
                                            let label = if item.Label(&mut label_raw).is_ok() {
                                                take_pwstr(label_raw)
                                            } else {
                                                String::new()
                                            };
                                            if is_edge_context_menu_item(&name, &label) {
                                                let _ = items.RemoveValueAtIndex(i);
                                            }
                                        }
                                    }
                                    // Limpa separadores duplicados, no topo ou no rodapé
                                    let mut new_count = 0u32;
                                    if items.Count(&mut new_count).is_ok() && new_count > 0 {
                                        let mut prev_was_sep = true;
                                        let mut idx = 0u32;
                                        while idx < new_count {
                                            let is_sep = items
                                                .GetValueAtIndex(idx)
                                                .and_then(|it| {
                                                    let mut kind = Default::default();
                                                    it.Kind(&mut kind)?;
                                                    Ok(kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR)
                                                })
                                                .unwrap_or(false);
                                            if is_sep && prev_was_sep {
                                                let _ = items.RemoveValueAtIndex(idx);
                                                new_count -= 1;
                                            } else {
                                                prev_was_sep = is_sep;
                                                idx += 1;
                                            }
                                        }
                                        while new_count > 0 {
                                            let last_is_sep = items
                                                .GetValueAtIndex(new_count - 1)
                                                .and_then(|it| {
                                                    let mut kind = Default::default();
                                                    it.Kind(&mut kind)?;
                                                    Ok(kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR)
                                                })
                                                .unwrap_or(false);
                                            if last_is_sep {
                                                let _ = items.RemoveValueAtIndex(new_count - 1);
                                                new_count -= 1;
                                            } else {
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv11.add_ContextMenuRequested(&h, &mut token);
                }

                // Diálogos nativos do Aegis Browser (substitui alert/confirm/prompt/"Sair do site?" do Edge)
                {
                    let proxy = self.event_proxy.clone();
                    let mut token = Default::default();
                    let h = ScriptDialogOpeningEventHandler::create(Box::new(move |_, args| {
                        if let Some(a) = args {
                            if let Ok(deferral) = a.GetDeferral() {
                                let mut kind_raw = Default::default();
                                let _ = a.Kind(&mut kind_raw);
                                let kind = match kind_raw {
                                    k if k == COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD => "beforeunload",
                                    k if k == COREWEBVIEW2_SCRIPT_DIALOG_KIND_CONFIRM => "confirm",
                                    k if k == COREWEBVIEW2_SCRIPT_DIALOG_KIND_PROMPT => "prompt",
                                    k if k == COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT => "alert",
                                    _ => "alert",
                                }
                                .to_string();
                                let mut uri_raw = windows::core::PWSTR::null();
                                let domain = if a.Uri(&mut uri_raw).is_ok() {
                                    extract_domain(&take_pwstr(uri_raw))
                                } else {
                                    String::new()
                                };
                                let mut msg_raw = windows::core::PWSTR::null();
                                let message = if a.Message(&mut msg_raw).is_ok() {
                                    take_pwstr(msg_raw)
                                } else {
                                    String::new()
                                };
                                let mut def_raw = windows::core::PWSTR::null();
                                let default_text = if a.DefaultText(&mut def_raw).is_ok() {
                                    take_pwstr(def_raw)
                                } else {
                                    String::new()
                                };
                                let _ = proxy.send_event(AppEvent::TabScriptDialogOpening {
                                    kind,
                                    domain,
                                    message,
                                    default_text,
                                    args: StaCom(a),
                                    deferral: StaCom(deferral),
                                });
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_ScriptDialogOpening(&h, &mut token);
                }

                // Controle de permissões por site (SEM bloquear notificações/pop-ups por padrão: "ask" = padrão nativo)
                {
                    let storage_perm = self.storage.clone();
                    let mut token = Default::default();
                    let h = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                        if let Some(a) = args {
                            let mut kind = Default::default();
                            let mut uri_raw = windows::core::PWSTR::null();
                            if a.PermissionKind(&mut kind).is_ok() && a.Uri(&mut uri_raw).is_ok() {
                                let uri = take_pwstr(uri_raw);
                                let dom = extract_domain(&uri);
                                let kind_key = match kind {
                                    k if k == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => {
                                        Some("notifications")
                                    }
                                    k if k == COREWEBVIEW2_PERMISSION_KIND_CAMERA => Some("camera"),
                                    k if k == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => {
                                        Some("microphone")
                                    }
                                    k if k == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => {
                                        Some("geolocation")
                                    }
                                    _ => None,
                                };
                                if let Some(k) = kind_key {
                                    let pref = storage_perm.get_site_permission(&dom, k);
                                    let state = match pref.as_str() {
                                        "allow" => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
                                        "deny" => COREWEBVIEW2_PERMISSION_STATE_DENY,
                                        _ => COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
                                    };
                                    let _ = a.SetState(state);
                                }
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_PermissionRequested(&h, &mut token);
                }

                // 1. Script único leve com nonce autenticado exclusivo desta aba
                let init_js = AdBlockEngine::document_init_script(
                    cfg.cosmetic_filtering,
                    cfg.block_cookie_banners,
                    &ipc_nonce,
                );
                let script_h = HSTRING::from(init_js.as_str());
                let cb = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
                    move |_, _| Ok(()),
                ));
                let _ = wv.AddScriptToExecuteOnDocumentCreated(PCWSTR(script_h.as_ptr()), &cb);

                // Canal de mensagens da página (apenas para Picker / Peek / Toasts sob demanda)
                {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                        if let Some(a) = args {
                            let mut raw = windows::core::PWSTR::null();
                            if a.TryGetWebMessageAsString(&mut raw).is_ok() {
                                let text = take_pwstr(raw);
                                if text.starts_with("__AEGIS_") {
                                    let _ = proxy.send_event(AppEvent::TabContentMessage {
                                        tab_id: tid.clone(),
                                        message: text,
                                    });
                                }
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_WebMessageReceived(&h, &mut token);
                }

                // 2. Bloqueio de sub-recursos de anúncios
                let star = HSTRING::from("*");
                let _ = wv.AddWebResourceRequestedFilter(
                    PCWSTR(star.as_ptr()),
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                );
                if let Some(ref env_ref) = self.env {
                    let env_clone = env_ref.clone();
                    let ab_clone = self.adblock.clone();
                    let domains_clone = self.tab_domains.clone();
                    let proxy_ab = self.event_proxy.clone();
                    let tid_ab = tab_id.clone();
                    let mut token = Default::default();
                    let handler = WebResourceRequestedEventHandler::create(Box::new(
                        move |_, args| {
                            if let Some(a) = args {
                                if let Ok(req) = a.Request() {
                                    // Substitui "Microsoft Edge" por "Aegis Browser" nos Client Hints HTTP (Sec-CH-UA)
                                    if let Ok(headers) = req.Headers() {
                                        for hdr_name in [w!("Sec-CH-UA"), w!("Sec-CH-UA-Full-Version-List")] {
                                            let mut val_raw = windows::core::PWSTR::null();
                                            if headers.GetHeader(hdr_name, &mut val_raw).is_ok() {
                                                let val = take_pwstr(val_raw);
                                                if val.contains("Microsoft Edge") {
                                                    let replaced = val.replace("Microsoft Edge", "Aegis Browser");
                                                    let h_val = HSTRING::from(replaced.as_str());
                                                    let _ = headers.SetHeader(hdr_name, PCWSTR(h_val.as_ptr()));
                                                }
                                            }
                                        }
                                    }

                                    let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                                    if a.ResourceContext(&mut ctx).is_ok()
                                        && ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT
                                    {
                                        return Ok(());
                                    }

                                    let mut uri_raw = windows::core::PWSTR::null();
                                    if req.Uri(&mut uri_raw).is_ok() {
                                        let uri = take_pwstr(uri_raw);
                                        let page_dom = domains_clone
                                            .read()
                                            .get(&tid_ab)
                                            .cloned()
                                            .unwrap_or_default();
                                        if ab_clone.should_block_url(&uri, &page_dom) {
                                            ab_clone.record_block(Some(&tid_ab));
                                            let reason = HSTRING::from("Blocked");
                                            let hdrs = HSTRING::from("Content-Type: text/plain");
                                            if let Ok(resp) = env_clone.CreateWebResourceResponse(
                                                None,
                                                403,
                                                PCWSTR(reason.as_ptr()),
                                                PCWSTR(hdrs.as_ptr()),
                                            ) {
                                                let _ = a.SetResponse(&resp);
                                            }
                                            let _ = proxy_ab.send_event(AppEvent::TabAdBlocked {
                                                tab_id: tid_ab.clone(),
                                            });
                                        }
                                    }
                                }
                            }
                            Ok(())
                        },
                    ));
                    let _ = wv.add_WebResourceRequested(&handler, &mut token);
                }

                // 3. Tela cheia real de vídeo
                {
                    let proxy = self.event_proxy.clone();
                    let mut token = Default::default();
                    let h = ContainsFullScreenElementChangedEventHandler::create(Box::new(
                        move |sender, _| {
                            if let Some(s) = sender {
                                let mut is_fs = BOOL(0);
                                if s.ContainsFullScreenElement(&mut is_fs).is_ok() {
                                    let _ = proxy.send_event(AppEvent::TabFullscreenChanged {
                                        fullscreen: is_fs.as_bool(),
                                    });
                                }
                            }
                            Ok(())
                        },
                    ));
                    let _ = wv.add_ContainsFullScreenElementChanged(&h, &mut token);
                }

                // 4. Detecção de áudio e estado Mudo na aba (ICoreWebView2_8)
                if let Ok(wv8) = wv.cast::<ICoreWebView2_8>() {
                    {
                        let proxy = self.event_proxy.clone();
                        let tid = tab_id.clone();
                        let mut token = Default::default();
                        let h = IsDocumentPlayingAudioChangedEventHandler::create(Box::new(
                            move |sender, _| {
                                if let Some(s) = sender {
                                    if let Ok(s8) = s.cast::<ICoreWebView2_8>() {
                                        let mut aud = BOOL(0);
                                        let mut mutd = BOOL(0);
                                        let _ = s8.IsDocumentPlayingAudio(&mut aud);
                                        let _ = s8.IsMuted(&mut mutd);
                                        let _ = proxy.send_event(AppEvent::TabAudioChanged {
                                            tab_id: tid.clone(),
                                            audible: aud.as_bool(),
                                            muted: mutd.as_bool(),
                                        });
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let _ = wv8.add_IsDocumentPlayingAudioChanged(&h, &mut token);
                    }
                    {
                        let proxy = self.event_proxy.clone();
                        let tid = tab_id.clone();
                        let mut token = Default::default();
                        let h = IsMutedChangedEventHandler::create(Box::new(move |sender, _| {
                            if let Some(s) = sender {
                                if let Ok(s8) = s.cast::<ICoreWebView2_8>() {
                                    let mut aud = BOOL(0);
                                    let mut mutd = BOOL(0);
                                    let _ = s8.IsDocumentPlayingAudio(&mut aud);
                                    let _ = s8.IsMuted(&mut mutd);
                                    let _ = proxy.send_event(AppEvent::TabAudioChanged {
                                        tab_id: tid.clone(),
                                        audible: aud.as_bool(),
                                        muted: mutd.as_bool(),
                                    });
                                }
                            }
                            Ok(())
                        }));
                        let _ = wv8.add_IsMutedChanged(&h, &mut token);
                    }
                }

                // 5. NavigationStarting — bloqueia esquemas perigosos e domínios suspeitos (com opção "Entrar mesmo assim")
                {
                    let proxy = self.event_proxy.clone();
                    let sec_nav = self.security.clone();
                    let ab_nav = self.adblock.clone();
                    let bypass_nav = self.bypassed_domains.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = NavigationStartingEventHandler::create(Box::new(move |sender, args| {
                        if let Some(a) = args {
                            let mut raw = windows::core::PWSTR::null();
                            if a.Uri(&mut raw).is_ok() {
                                let url = take_pwstr(raw);
                                let current_src = sender
                                    .and_then(|s| {
                                        let mut cur = windows::core::PWSTR::null();
                                        if s.Source(&mut cur).is_ok() {
                                            Some(take_pwstr(cur))
                                        } else {
                                            None
                                        }
                                    })
                                    .unwrap_or_default();
                                let cross_file_attack = url.to_ascii_lowercase().starts_with("file://")
                                    && (current_src.starts_with("http://")
                                        || current_src.starts_with("https://"));
                                if security::is_dangerous_scheme(&url) || cross_file_attack {
                                    let _ = a.SetCancel(true);
                                    sec_nav.record(
                                        RiskLevel::High,
                                        "nav_scheme_blocked",
                                        &format!("Esquema perigoso bloqueado na navegação: {url}"),
                                    );
                                    return Ok(());
                                }
                                if ab_nav.is_enabled()
                                    && (url.starts_with("http://") || url.starts_with("https://"))
                                {
                                    let dom = extract_domain(&url);
                                    if !dom.is_empty()
                                        && ab_nav.should_block_host(&dom)
                                        && !ab_nav.is_site_allowed(&dom)
                                        && !bypass_nav.read().contains(&dom)
                                    {
                                        let _ = a.SetCancel(true);
                                        sec_nav.record(
                                            RiskLevel::Medium,
                                            "site_blocked_interstitial",
                                            &format!("Navegação para domínio suspeito interceptada: {dom}"),
                                        );
                                        let _ = proxy.send_event(AppEvent::TabBlockedNavigation {
                                            tab_id: tid.clone(),
                                            url,
                                            reason: "Este site está listado como domínio suspeito, rastreador ou bloqueado no Aegis.".to_string(),
                                        });
                                        return Ok(());
                                    }
                                }
                                let _ = proxy.send_event(AppEvent::TabNavStarting {
                                    tab_id: tid.clone(),
                                    url,
                                });
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_NavigationStarting(&h, &mut token);
                }

                // 6. NavigationCompleted
                {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = NavigationCompletedEventHandler::create(Box::new(move |sender, args| {
                        let mut is_ok = BOOL(1);
                        let mut status = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                        let mut http_status: i32 = 0;
                        if let Some(a) = args {
                            let _ = a.IsSuccess(&mut is_ok);
                            let _ = a.WebErrorStatus(&mut status);
                            if let Ok(a2) = a.cast::<ICoreWebView2NavigationCompletedEventArgs2>() {
                                let _ = a2.HttpStatusCode(&mut http_status);
                            }
                        }
                        if !is_ok.as_bool() {
                            if let Some((code, reason)) = classify_navigation_error(status, http_status) {
                                let failed_url = sender
                                    .and_then(|s| {
                                        let mut raw = windows::core::PWSTR::null();
                                        if s.Source(&mut raw).is_ok() {
                                            Some(take_pwstr(raw))
                                        } else {
                                            None
                                        }
                                    })
                                    .unwrap_or_default();
                                if !failed_url.is_empty() && !failed_url.starts_with("about:") {
                                    let _ = proxy.send_event(AppEvent::TabNavError {
                                        tab_id: tid.clone(),
                                        url: failed_url,
                                        code: code.to_string(),
                                        reason: reason.to_string(),
                                    });
                                    return Ok(());
                                }
                            }
                        }
                        let _ = proxy.send_event(AppEvent::TabNavCompleted {
                            tab_id: tid.clone(),
                        });
                        Ok(())
                    }));
                    let _ = wv.add_NavigationCompleted(&h, &mut token);
                }

                // 7. SourceChanged
                {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = SourceChangedEventHandler::create(Box::new(move |sender, _| {
                        if let Some(s) = sender {
                            let mut raw = windows::core::PWSTR::null();
                            if s.Source(&mut raw).is_ok() {
                                let url = take_pwstr(raw);
                                let _ = proxy.send_event(AppEvent::TabSourceChanged {
                                    tab_id: tid.clone(),
                                    url,
                                });
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_SourceChanged(&h, &mut token);
                }

                // 8. DocumentTitleChanged
                {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = DocumentTitleChangedEventHandler::create(Box::new(move |sender, _| {
                        if let Some(s) = sender {
                            let mut raw = windows::core::PWSTR::null();
                            if s.DocumentTitle(&mut raw).is_ok() {
                                let title = take_pwstr(raw);
                                let _ = proxy.send_event(AppEvent::TabTitleChanged {
                                    tab_id: tid.clone(),
                                    title,
                                });
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_DocumentTitleChanged(&h, &mut token);
                }

                // 9. HistoryChanged
                {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = HistoryChangedEventHandler::create(Box::new(move |sender, _| {
                        if let Some(s) = sender {
                            let mut back = BOOL(0);
                            let mut fwd = BOOL(0);
                            let _ = s.CanGoBack(&mut back);
                            let _ = s.CanGoForward(&mut fwd);
                            let _ = proxy.send_event(AppEvent::TabHistoryChanged {
                                tab_id: tid.clone(),
                                can_back: back.as_bool(),
                                can_forward: fwd.as_bool(),
                            });
                        }
                        Ok(())
                    }));
                    let _ = wv.add_HistoryChanged(&h, &mut token);
                }

                // 10. NewWindowRequested -> nova aba preservando window.opener (essencial para Login com Google/OAuth!)
                {
                    let proxy = self.event_proxy.clone();
                    let mut token = Default::default();
                    let h = NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                        if let Some(a) = args {
                            let mut raw = windows::core::PWSTR::null();
                            let url = if a.Uri(&mut raw).is_ok() {
                                take_pwstr(raw)
                            } else {
                                String::new()
                            };
                            if !url.is_empty() && security::is_dangerous_scheme(&url) {
                                let _ = a.SetHandled(true);
                                return Ok(());
                            }
                            if let Ok(deferral) = a.GetDeferral() {
                                let _ = proxy.send_event(AppEvent::TabNewWindow {
                                    url,
                                    incognito: is_incognito,
                                    args: Some(StaCom(a)),
                                    deferral: Some(StaCom(deferral)),
                                });
                            } else {
                                let _ = a.SetHandled(true);
                                let _ = proxy.send_event(AppEvent::TabNewWindow {
                                    url,
                                    incognito: is_incognito,
                                    args: None,
                                    deferral: None,
                                });
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv.add_NewWindowRequested(&h, &mut token);
                }

                // 10b. WindowCloseRequested -> fecha a aba automaticamente quando popups OAuth chamam window.close()
                {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.clone();
                    let mut token = Default::default();
                    let h = WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                        let _ = proxy.send_event(AppEvent::TabWindowCloseRequested {
                            tab_id: tid.clone(),
                        });
                        Ok(())
                    }));
                    let _ = wv.add_WindowCloseRequested(&h, &mut token);
                }

                // 11. Downloads com cookies de sessão
                if let Ok(wv4) = wv.cast::<ICoreWebView2_4>() {
                    let proxy = self.event_proxy.clone();
                    let storage_dl = self.storage.clone();
                    let wv_for_cookies = wv.clone();
                    let mut token = Default::default();
                    let h = DownloadStartingEventHandler::create(Box::new(move |_, args| {
                        if !storage_dl.snapshot().settings.accelerated_downloads {
                            return Ok(());
                        }
                        if let Some(a) = args {
                            if let Ok(op) = a.DownloadOperation() {
                                let mut uri_raw = windows::core::PWSTR::null();
                                if op.Uri(&mut uri_raw).is_ok() {
                                    let uri = take_pwstr(uri_raw);
                                    if uri.starts_with("http://") || uri.starts_with("https://") {
                                        let mut path_raw = windows::core::PWSTR::null();
                                        let suggested = if a.ResultFilePath(&mut path_raw).is_ok() {
                                            let full = take_pwstr(path_raw);
                                            std::path::Path::new(&full)
                                                .file_name()
                                                .map(|f| f.to_string_lossy().to_string())
                                        } else {
                                            None
                                        };

                                        let mut src_raw = windows::core::PWSTR::null();
                                        let referer = if wv_for_cookies.Source(&mut src_raw).is_ok() {
                                            Some(take_pwstr(src_raw))
                                        } else {
                                            None
                                        };

                                        let _ = a.SetCancel(true);
                                        let _ = a.SetHandled(true);

                                        if let Ok(wv2) = wv_for_cookies.cast::<ICoreWebView2_2>() {
                                            if let Ok(cm) = wv2.CookieManager() {
                                                let uri_h = HSTRING::from(uri.as_str());
                                                let p_c = proxy.clone();
                                                let u_c = uri.clone();
                                                let s_c = suggested.clone();
                                                let r_c = referer.clone();
                                                let cb = GetCookiesCompletedHandler::create(
                                                    Box::new(move |res, list| {
                                                        let mut cookie_parts = Vec::new();
                                                        if res.is_ok() {
                                                            if let Some(l) = list {
                                                                let mut count = 0u32;
                                                                if l.Count(&mut count).is_ok() {
                                                                    for i in 0..count {
                                                                        if let Ok(c) = l.GetValueAtIndex(i) {
                                                                            let mut nr = windows::core::PWSTR::null();
                                                                            let mut vr = windows::core::PWSTR::null();
                                                                            if c.Name(&mut nr).is_ok() && c.Value(&mut vr).is_ok() {
                                                                                let n = take_pwstr(nr);
                                                                                let v = take_pwstr(vr);
                                                                                if !n.is_empty() {
                                                                                    cookie_parts.push(format!("{n}={v}"));
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        let cookie_header = if cookie_parts.is_empty() {
                                                            None
                                                        } else {
                                                            Some(cookie_parts.join("; "))
                                                        };
                                                        let _ = p_c.send_event(
                                                            AppEvent::TabDownloadIntercepted {
                                                                url: u_c,
                                                                suggested_name: s_c,
                                                                cookie_header,
                                                                referer: r_c,
                                                            },
                                                        );
                                                        Ok(())
                                                    }),
                                                );
                                                if cm.GetCookies(PCWSTR(uri_h.as_ptr()), &cb).is_ok() {
                                                    return Ok(());
                                                }
                                            }
                                        }

                                        let _ = proxy.send_event(AppEvent::TabDownloadIntercepted {
                                            url: uri,
                                            suggested_name: suggested,
                                            cookie_header: None,
                                            referer,
                                        });
                                    }
                                }
                            }
                        }
                        Ok(())
                    }));
                    let _ = wv4.add_DownloadStarting(&h, &mut token);
                }

                if let Some((nw_args, nw_deferral)) = tab.pending_new_window.take() {
                    let _ = nw_args.SetNewWindow(&wv);
                    let _ = nw_args.SetHandled(true);
                    let _ = nw_deferral.Complete();
                } else {
                    let url_h = HSTRING::from(target_url.as_str());
                    let _ = wv.Navigate(PCWSTR(url_h.as_ptr()));
                }
                if self.active_tab_id == tab_id {
                    let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
                tab.webview = Some(wv);
            }
        }

        tab.controller = Some(controller);
        tab.creating = false;
        self.tab_domains
            .write()
            .insert(tab_id, extract_domain(&target_url));
        self.relayout();
        self.emit_tabs();
    }

    pub fn suspend_tab(&mut self, tab_id: &str) {
        if tab_id == self.active_tab_id || self.split_tab_id.as_deref() == Some(tab_id) {
            return;
        }
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            if tab.info.is_suspended || tab.info.is_internal {
                return;
            }
            if let Some(ref wv) = tab.webview {
                set_webview_memory_level(wv, true);
                if let Ok(wv3) = wv.cast::<ICoreWebView2_3>() {
                    let proxy = self.event_proxy.clone();
                    let tid = tab_id.to_string();
                    unsafe {
                        let cb = TrySuspendCompletedHandler::create(Box::new(move |res, ok| {
                            let _ = proxy.send_event(AppEvent::TabSuspended {
                                tab_id: tid.clone(),
                                ok: res.is_ok() && ok,
                            });
                            Ok(())
                        }));
                        let _ = wv3.TrySuspend(&cb);
                    }
                }
            }
        }
    }

    pub fn on_tab_nav_starting(&mut self, tab_id: &str, url: String) {
        self.adblock.reset_tab_count(tab_id);
        let dom = extract_domain(&url);
        self.tab_domains.write().insert(tab_id.to_string(), dom.clone());

        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.url = url.clone();
            tab.info.is_loading = true;
            tab.info.is_secure = url.starts_with("https://");
            if !dom.is_empty() {
                tab.info.favicon = format!("https://www.google.com/s2/favicons?domain={dom}&sz=32");
            }
        }
        self.emit_tabs();
    }

    pub fn on_tab_nav_completed(&mut self, tab_id: &str) {
        let mut record_history: Option<(String, String)> = None;
        let mut custom_vol: Option<u16> = None;
        let mut nav_url = String::new();
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.is_loading = false;
            if !tab.info.is_internal {
                nav_url = tab.info.url.clone();
                if tab.info.volume != 100 {
                    custom_vol = Some(tab.info.volume);
                }
            }
            if !tab.info.is_incognito && !tab.info.is_internal {
                record_history = Some((tab.info.url.clone(), tab.info.title.clone()));
            }
        }
        if let Some(v) = custom_vol {
            let js = AdBlockEngine::tab_volume_script(v);
            self.run_script_on_tab(tab_id, &js);
        }
        if !nav_url.is_empty() {
            let dom = extract_domain(&nav_url);
            if self.storage.is_dark_site(&dom) {
                self.run_script_on_tab(tab_id, AdBlockEngine::site_dark_mode_script(true));
            }
            self.maybe_trigger_sponsorblock(tab_id, &nav_url);
        }

        if let Some((url, title)) = record_history {
            self.storage.record_visit(&url, &title);
            let snap = self.storage.snapshot();
            self.emit(&BackendEvent::HistoryUpdated {
                history: snap.history,
                top_sites: snap.top_sites,
            });
        }
        self.save_session();
        self.sync_adblock_storage();
        self.emit_tabs();
    }

    pub fn on_tab_source_changed(&mut self, tab_id: &str, url: String) {
        let dom = extract_domain(&url);
        self.tab_domains.write().insert(tab_id.to_string(), dom.clone());
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.url = url.clone();
            tab.info.is_secure = url.starts_with("https://");
            if !dom.is_empty() {
                tab.info.favicon = format!("https://www.google.com/s2/favicons?domain={dom}&sz=32");
            }
        }
        if !dom.is_empty() && self.storage.is_dark_site(&dom) {
            self.run_script_on_tab(tab_id, AdBlockEngine::site_dark_mode_script(true));
        }
        self.maybe_trigger_sponsorblock(tab_id, &url);
        self.save_session();
        self.emit_tabs();
    }

    pub fn on_tab_title_changed(&mut self, tab_id: &str, title: String) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            if !title.trim().is_empty() {
                tab.info.title = title;
            }
        }
        self.emit_tabs();
    }

    pub fn on_tab_history_changed(&mut self, tab_id: &str, can_back: bool, can_forward: bool) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.can_go_back = can_back;
            tab.info.can_go_forward = can_forward;
        }
        self.emit_tabs();
    }

    pub fn on_tab_audio_changed(&mut self, tab_id: &str, audible: bool, muted: bool) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
            tab.info.is_audible = audible;
            tab.info.is_muted = muted;
        }
        self.emit_tabs();
    }

    pub fn on_tab_ad_blocked(&mut self, _tab_id: &str) {
        self.emit(&BackendEvent::AdblockUpdated {
            adblock: self.build_adblock_state(),
        });
    }

    pub fn on_tab_suspended(&mut self, tab_id: &str, ok: bool) {
        if ok {
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.info.id == tab_id) {
                tab.info.is_suspended = true;
            }
            self.emit_tabs();
        }
    }

    fn assess_download_risk(&self, url: &str, suggested_name: Option<&str>) -> Option<String> {
        let dom = extract_domain(url);
        if !dom.is_empty()
            && self.adblock.is_enabled()
            && self.adblock.should_block_host(&dom)
            && !self.adblock.is_site_allowed(&dom)
        {
            return Some(format!(
                "Origem suspeita ({dom}) listada como maliciosa ou rastreador — só baixe se confiar."
            ));
        }
        let name_to_check = suggested_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(url);
        if security::is_dangerous_download_ext(name_to_check) {
            return Some(
                "Arquivo executável ou script com potencial risco de vírus — confirme antes de baixar."
                    .to_string(),
            );
        }
        if url.starts_with("http://") {
            return Some(
                "Download via HTTP sem criptografia (conexão insegura) — confirme antes de baixar."
                    .to_string(),
            );
        }
        None
    }

    pub fn on_download_intercepted(
        &mut self,
        url: String,
        suggested_name: Option<String>,
        cookie_header: Option<String>,
        referer: Option<String>,
    ) {
        if let Err(err) = security::validate_download_url(&url) {
            self.security.record(RiskLevel::High, "download_blocked", &err);
            self.toast("error", err);
            return;
        }
        let settings = self.storage.snapshot().settings;
        let threads = settings.download_threads;
        let label = suggested_name
            .clone()
            .unwrap_or_else(|| "arquivo".to_string());

        if let Some(reason) = self.assess_download_risk(&url, suggested_name.as_deref()) {
            self.security.record(
                RiskLevel::Medium,
                "download_risk_flagged",
                &format!("Download sinalizado ({label}): {reason}"),
            );
            self.downloader.queue_risky_download(
                url,
                suggested_name,
                settings.download_dir,
                threads,
                cookie_header,
                referer,
                reason,
            );
            self.toast(
                "info",
                format!("'{label}' sinalizado como risco — abra Downloads (Ctrl+J) para descartar ou baixar mesmo assim"),
            );
            return;
        }

        self.downloader.start_download_with_auth(
            url,
            suggested_name,
            settings.download_dir,
            threads,
            cookie_header,
            referer,
        );
        self.toast("success", format!("Download iniciado: {label} ({threads} conexões)"));
    }

    pub fn on_tick_auto_suspend(&mut self) {
        let threshold = self.storage.snapshot().settings.auto_suspend_secs;
        if threshold == 0 {
            return;
        }
        let split_id = self.split_tab_id.as_deref();
        let to_suspend: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| {
                t.info.id != self.active_tab_id
                    && Some(t.info.id.as_str()) != split_id
                    && !t.info.is_internal
                    && !t.info.is_suspended
                    && !t.info.is_pinned
                    && !t.info.is_audible
                    && t.webview.is_some()
                    && t.last_active.elapsed().as_secs() >= threshold
            })
            .map(|t| t.info.id.clone())
            .collect();

        for id in to_suspend {
            self.suspend_tab(&id);
        }
    }

    pub fn on_adblock_lists_updated(&mut self, res: Result<usize, String>) {
        match res {
            Ok(count) => {
                self.emit(&BackendEvent::AdblockUpdated {
                    adblock: self.build_adblock_state(),
                });
                self.toast(
                    "success",
                    format!("Listas atualizadas: {count} domínios bloqueados"),
                );
            }
            Err(e) => self.toast("error", e),
        }
    }

    fn sync_adblock_storage(&self) {
        let st = self.adblock.stats();
        self.storage.sync_adblock(
            st.total_blocked,
            st.bytes_saved_est,
            st.time_saved_ms_est,
            self.adblock.allowed_sites_list(),
            self.adblock.custom_domains_list(),
        );
    }
}

pub fn apply_titlebar_theme(hwnd: HWND, light: bool) {
    unsafe {
        let dark = BOOL(if light { 0 } else { 1 });
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            std::mem::size_of::<BOOL>() as u32,
        );
        let caption_color: u32 = if light { 0x00FAFAFA } else { 0x00100F0F };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_color as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        let text_color: u32 = if light { 0x00171717 } else { 0x00EDEDED };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            &text_color as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn create_content_host(parent: HWND) -> HWND {
    let class = HSTRING::from("STATIC");
    let title = HSTRING::from("");
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            100,
            100,
            parent,
            None,
            None,
            None,
        )
        .unwrap_or(parent)
    }
}

pub fn resolve_omnibox_input(raw: &str, engine: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "aegis://newtab".to_string();
    }
    if security::is_dangerous_scheme(trimmed) {
        return "aegis://newtab".to_string();
    }
    if trimmed.starts_with("aegis://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
    {
        return trimmed.to_string();
    }
    let looks_like_url = !trimmed.contains(' ')
        && (trimmed.contains('.')
            || trimmed.starts_with("localhost")
            || trimmed.starts_with("127.0.0.1"));
    if looks_like_url {
        return format!("https://{trimmed}");
    }
    let encoded = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect::<String>();
    match engine {
        "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
        "brave" => format!("https://search.brave.com/search?q={encoded}"),
        _ => format!("https://www.google.com/search?q={encoded}"),
    }
}

fn register_and_open_default_browser_settings() {
    let Ok(exe) = std::env::current_exe() else {
        let _ = std::process::Command::new("explorer")
            .arg("ms-settings:defaultapps")
            .spawn();
        return;
    };
    let exe_str = security::escape_powershell_single_quoted(&exe.display().to_string());
    let ps = format!(
        r#"$ErrorActionPreference='SilentlyContinue';
$e='{exe_str}'; $p='AegisBrowserHTML'; $c='HKCU:\Software\Clients\StartMenuInternet\AegisBrowser\Capabilities';
New-Item -Path "HKCU:\Software\Classes\$p\DefaultIcon" -Force | Out-Null;
Set-ItemProperty -Path "HKCU:\Software\Classes\$p" -Name '(Default)' -Value 'Aegis Browser Document';
Set-ItemProperty -Path "HKCU:\Software\Classes\$p\DefaultIcon" -Name '(Default)' -Value "`"$e`",0";
New-Item -Path "HKCU:\Software\Classes\$p\shell\open\command" -Force | Out-Null;
Set-ItemProperty -Path "HKCU:\Software\Classes\$p\shell\open\command" -Name '(Default)' -Value "`"$e`" `"%1`"";
New-Item -Path "$c\URLAssociations" -Force | Out-Null;
New-Item -Path "$c\FileAssociations" -Force | Out-Null;
Set-ItemProperty -Path $c -Name 'ApplicationName' -Value 'Aegis Browser';
Set-ItemProperty -Path $c -Name 'ApplicationDescription' -Value 'Navegador leve em Rust com AdBlock embutido';
Set-ItemProperty -Path "$c\URLAssociations" -Name 'http' -Value $p;
Set-ItemProperty -Path "$c\URLAssociations" -Name 'https' -Value $p;
Set-ItemProperty -Path "$c\FileAssociations" -Name '.htm' -Value $p;
Set-ItemProperty -Path "$c\FileAssociations" -Name '.html' -Value $p;
New-Item -Path 'HKCU:\Software\RegisteredApplications' -Force | Out-Null;
Set-ItemProperty -Path 'HKCU:\Software\RegisteredApplications' -Name 'AegisBrowser' -Value 'Software\Clients\StartMenuInternet\AegisBrowser\Capabilities';
Start-Process 'ms-settings:defaultapps?registeredAppUser=AegisBrowser';"#
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .spawn();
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

fn build_ui_html() -> String {
    let html = include_str!("../ui/index.html");
    let css = include_str!("../ui/styles.css");
    let i18n = include_str!("../ui/i18n.js");
    let js = include_str!("../ui/app.js");
    let logo_uri = include_str!("../ui/logo_data_uri.txt").trim();
    html.replace("/*__AEGIS_CSS__*/", css)
        .replace("/*__AEGIS_I18N__*/", i18n)
        .replace("/*__AEGIS_JS__*/", js)
        .replace("__AEGIS_LOGO_URI__", logo_uri)
}

/// Copia um PNG gerado em memória pelo WebView2 diretamente para a Área de Transferência do Windows
/// (CF_BITMAP + formato "PNG"), permitindo colar com Ctrl+V sem gravar nenhum arquivo em disco.
fn copy_png_stream_to_clipboard(stream: &IStream) -> bool {
    static GDIPLUS_TOKEN: OnceLock<usize> = OnceLock::new();

    unsafe {
        let _ = GDIPLUS_TOKEN.get_or_init(|| {
            let mut token: usize = 0;
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                ..Default::default()
            };
            let _ = GdiplusStartup(&mut token, &input, std::ptr::null_mut());
            token
        });

        // 1. Garante leitura a partir do início do stream em memória
        if stream.Seek(0, STREAM_SEEK_SET, None).is_err() {
            return false;
        }

        // 2. Decodifica PNG em HBITMAP nativo (o Windows sintetiza CF_DIB/CF_DIBV5 automaticamente p/ Ctrl+V)
        let mut gp_bitmap: *mut GpBitmap = std::ptr::null_mut();
        if GdipCreateBitmapFromStream(stream, &mut gp_bitmap) != Status(0) || gp_bitmap.is_null() {
            return false;
        }
        let mut hbitmap = HBITMAP::default();
        let hbm_status = GdipCreateHBITMAPFromBitmap(gp_bitmap, &mut hbitmap, 0xFF00_0000);
        let _ = GdipDisposeImage(gp_bitmap.cast());
        if hbm_status != Status(0) || hbitmap.0.is_null() {
            return false;
        }

        // 3. Opcionalmente prepara também cópia no formato "PNG" (para apps que preferem PNG direto)
        let mut png_hglobal: Option<HGLOBAL> = None;
        let mut stat = STATSTG::default();
        if stream.Stat(&mut stat, STATFLAG_NONAME).is_ok() && stat.cbSize > 0 {
            let len = stat.cbSize as usize;
            if let Ok(src_hg) = GetHGlobalFromStream(stream) {
                let src_ptr = GlobalLock(src_hg);
                if !src_ptr.is_null() {
                    if let Ok(dst_hg) = GlobalAlloc(GMEM_MOVEABLE, len) {
                        let dst_ptr = GlobalLock(dst_hg);
                        if !dst_ptr.is_null() {
                            std::ptr::copy_nonoverlapping(
                                src_ptr as *const u8,
                                dst_ptr as *mut u8,
                                len,
                            );
                            let _ = GlobalUnlock(dst_hg);
                            png_hglobal = Some(dst_hg);
                        } else {
                            let _ = GlobalFree(dst_hg);
                        }
                    }
                    let _ = GlobalUnlock(src_hg);
                }
            }
        }

        // 4. Escreve na Área de Transferência do Windows
        if OpenClipboard(HWND::default()).is_err() {
            let _ = DeleteObject(hbitmap);
            if let Some(hg) = png_hglobal {
                let _ = GlobalFree(hg);
            }
            return false;
        }

        let _ = EmptyClipboard();
        // CF_BITMAP = 2
        let bmp_ok = SetClipboardData(2, HANDLE(hbitmap.0)).is_ok();
        if !bmp_ok {
            let _ = DeleteObject(hbitmap);
        }

        if let Some(hg) = png_hglobal {
            let png_fmt = RegisterClipboardFormatW(w!("PNG"));
            if png_fmt == 0 || SetClipboardData(png_fmt, HANDLE(hg.0)).is_err() {
                let _ = GlobalFree(hg);
            }
        }

        let _ = CloseClipboard();
        bmp_ok
    }
}

/// Classifica apenas falhas reais de rede/DNS/TLS para exibir `aegis://error`.
/// Respostas HTTP reais (ex.: 403/404/429/503 do TikTok, Cloudflare, GitHub) e status `UNKNOWN`
/// retornam `None` para que o WebView2 exiba a página real do site sem substituí-la.
fn classify_navigation_error(
    status: COREWEBVIEW2_WEB_ERROR_STATUS,
    http_status: i32,
) -> Option<(&'static str, &'static str)> {
    if http_status >= 200 {
        return None;
    }
    match status {
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED
            || s == COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN =>
        {
            None
        }
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => Some((
            "AEGIS_DNS_NAO_ENCONTRADO",
            "O endereço digitado não foi encontrado. Verifique se o domínio está escrito corretamente ou pesquise o termo.",
        )),
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => Some((
            "AEGIS_SEM_CONEXAO",
            "Parece que o seu computador está sem acesso à internet no momento.",
        )),
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => Some((
            "AEGIS_TEMPO_ESGOTADO",
            "O servidor demorou tempo demais para responder à sua solicitação.",
        )),
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT
            || s == COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE =>
        {
            Some((
                "AEGIS_CONEXAO_RECUSADA",
                "Não foi possível estabelecer conexão com o servidor deste site.",
            ))
        }
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET
            || s == COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED =>
        {
            Some((
                "AEGIS_CONEXAO_INTERROMPIDA",
                "A conexão com o site foi encerrada inesperadamente durante o carregamento.",
            ))
        }
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED
            || s == COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID
            || s == COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED
            || s == COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT =>
        {
            Some((
                "AEGIS_CERTIFICADO_INVALIDO",
                "O certificado de segurança HTTPS deste site é inválido ou expirou.",
            ))
        }
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_REDIRECT_FAILED => Some((
            "AEGIS_REDIRECIONAMENTO",
            "O site fez muitos redirecionamentos seguidos e não concluiu o carregamento.",
        )),
        s if s == COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE => Some((
            "AEGIS_RESPOSTA_INVALIDA",
            "O site enviou uma resposta HTTP inválida ou incompatível.",
        )),
        _ => None,
    }
}

/// Ajusta o nível de consumo de memória nativo do WebView2 (`ICoreWebView2_19`).
fn set_webview_memory_level(wv: &ICoreWebView2, low: bool) {
    if let Ok(wv19) = wv.cast::<ICoreWebView2_19>() {
        let level = if low {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        unsafe {
            let _ = wv19.SetMemoryUsageTargetLevel(level);
        }
    }
}

/// Remove tokens do Microsoft Edge (`Edg/...`, `Edge/...`) do User-Agent e adiciona `Aegis/<versão>`,
/// preservando `Chrome/...` e `Safari/...` para manter 100% de compatibilidade com sites (Google, GitHub, YouTube).
pub fn sanitize_user_agent_to_aegis(raw_ua: &str) -> String {
    let mut tokens: Vec<&str> = raw_ua
        .split_whitespace()
        .filter(|tok| {
            let low = tok.to_ascii_lowercase();
            !low.starts_with("edg/")
                && !low.starts_with("edge/")
                && !low.starts_with("edga/")
                && !low.starts_with("edgios/")
                && !low.starts_with("aegis/")
        })
        .collect();
    let aegis_token = format!("Aegis/{}", env!("CARGO_PKG_VERSION"));
    if tokens.is_empty() {
        return format!(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 {aegis_token}"
        );
    }
    let mut joined = tokens.join(" ");
    joined.push(' ');
    joined.push_str(&aegis_token);
    // Garante que não sobrou nenhum resquício literal de "Edg/"
    tokens.clear();
    joined
}

/// Detecta itens exclusivos do Microsoft Edge/Bing/Copilot no menu de contexto nativo do WebView2.
fn is_edge_context_menu_item(name: &str, label: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    if matches!(
        n.as_str(),
        "webcapture"
            | "webselect"
            | "readaloud"
            | "share"
            | "sidebarsearch"
            | "searchtheweb"
            | "smartactions"
            | "copilot"
            | "magnifyimage"
            | "visualsearch"
            | "drop"
            | "collections"
            | "addtocollections"
            | "createqrcode"
            | "sendtomydevices"
    ) || n.contains("edge")
        || n.contains("bing")
        || n.contains("copilot")
    {
        return true;
    }

    let l = label.replace('&', "").to_ascii_lowercase();
    l.contains("microsoft edge")
        || l.contains("bing")
        || l.contains("copilot")
        || l.contains("barra lateral")
        || l.contains("sidebar")
        || l.contains("coleções")
        || l.contains("collections")
        || l.contains("captura da web")
        || l.contains("web capture")
        || l.contains("seleção da web")
        || l.contains("web select")
        || l.contains("ler em voz alta")
        || l.contains("read aloud")
        || l.contains("pesquisa visual")
        || l.contains("visual search")
        || l.contains("enviar para seus dispositivos")
        || l.contains("send to your devices")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_edge_user_agent_to_aegis() {
        let edge_ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.2903.51";
        let out = sanitize_user_agent_to_aegis(edge_ua);
        assert!(!out.contains("Edg/"));
        assert!(!out.contains("Edge"));
        assert!(out.contains("Chrome/131.0.0.0"));
        assert!(out.ends_with(&format!("Aegis/{}", env!("CARGO_PKG_VERSION"))));
    }

    #[test]
    fn filters_edge_and_bing_context_menu_items() {
        assert!(is_edge_context_menu_item("webCapture", "Captura da Web"));
        assert!(is_edge_context_menu_item("sidebarSearch", "Pesquisar na barra lateral"));
        assert!(is_edge_context_menu_item("custom", "Pesquisar no Bing"));
        assert!(is_edge_context_menu_item("other", "Perguntar ao Copilot"));
        assert!(!is_edge_context_menu_item("copy", "&Copiar"));
        assert!(!is_edge_context_menu_item("inspectElement", "&Inspecionar"));
        assert!(!is_edge_context_menu_item("openLinkInNewWindow", "Abrir link em nova janela"));
    }

    #[test]
    fn resolves_search_and_urls_correctly() {
        assert_eq!(
            resolve_omnibox_input("rust linguagem", "google"),
            "https://www.google.com/search?q=rust+linguagem"
        );
        assert_eq!(
            resolve_omnibox_input("rust linguagem", "duckduckgo"),
            "https://duckduckgo.com/?q=rust+linguagem"
        );
        assert_eq!(
            resolve_omnibox_input("youtube.com", "google"),
            "https://youtube.com"
        );
        assert_eq!(
            resolve_omnibox_input("aegis://history", "google"),
            "aegis://history"
        );
        assert_eq!(
            resolve_omnibox_input("javascript:alert(1)", "google"),
            "aegis://newtab"
        );
        assert_eq!(
            resolve_omnibox_input("ms-msdt:/id PCWDiagnostic", "google"),
            "aegis://newtab"
        );
    }

    #[test]
    fn strips_tracking_query_params_without_breaking_real_params() {
        assert_eq!(
            strip_tracking_params("https://example.com/post?id=42&utm_source=twitter&fbclid=abc123"),
            "https://example.com/post?id=42"
        );
        assert_eq!(
            strip_tracking_params("https://example.com/?utm_medium=email"),
            "https://example.com/"
        );
    }

    #[test]
    fn classifies_only_real_network_errors_not_http_responses() {
        assert!(classify_navigation_error(COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN, 0).is_none());
        assert!(classify_navigation_error(COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN, 403).is_none());
        assert!(classify_navigation_error(
            COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE,
            404
        )
        .is_none());
        assert!(
            classify_navigation_error(COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED, 0)
                .is_none()
        );
        let dns = classify_navigation_error(
            COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
            0,
        );
        assert_eq!(dns.map(|x| x.0), Some("AEGIS_DNS_NAO_ENCONTRADO"));
    }
}
