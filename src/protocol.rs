use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::importer::{DetectedBrowser, ImportSummary};

fn default_ask() -> String {
    "ask".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SitePermissions {
    #[serde(default = "default_ask")]
    pub notifications: String,
    #[serde(default = "default_ask")]
    pub camera: String,
    #[serde(default = "default_ask")]
    pub microphone: String,
    #[serde(default = "default_ask")]
    pub geolocation: String,
}

impl Default for SitePermissions {
    fn default() -> Self {
        Self {
            notifications: default_ask(),
            camera: default_ask(),
            microphone: default_ask(),
            geolocation: default_ask(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordEntryView {
    pub id: String,
    pub domain: String,
    pub url: String,
    pub username: String,
    pub password: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub download_url: Option<String>,
    pub notes: Option<String>,
    pub checking: bool,
    pub downloading: bool,
    pub last_checked: Option<String>,
    pub error: Option<String>,
}

impl Default for UpdateStatus {
    fn default() -> Self {
        Self {
            current_version: env!("CARGO_PKG_VERSION").to_string(),
            latest_version: None,
            update_available: false,
            download_url: None,
            notes: None,
            checking: false,
            downloading: false,
            last_checked: None,
            error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabInfo {
    pub id: String,
    pub workspace_id: String,
    pub title: String,
    pub url: String,
    pub favicon: String,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_incognito: bool,
    pub is_pinned: bool,
    pub is_suspended: bool,
    pub is_internal: bool,
    pub blocked_count: u64,
    pub is_secure: bool,
    pub zoom: f64,
    pub is_audible: bool,
    pub is_muted: bool,
    pub volume: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    pub url: String,
    pub title: String,
    pub visited_at: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkItem {
    pub url: String,
    pub title: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopSiteItem {
    pub url: String,
    pub title: String,
    pub domain: String,
    pub visits: u64,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdblockStats {
    pub total_blocked: u64,
    pub bytes_saved_est: u64,
    pub time_saved_ms_est: u64,
    pub rules_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdblockState {
    pub enabled: bool,
    pub stats: AdblockStats,
    pub allowed_sites: Vec<String>,
    pub custom_domains: Vec<String>,
    pub current_domain: String,
    pub current_site_allowed: bool,
    pub current_tab_blocked: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub file_path: String,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub speed_bps: u64,
    pub threads: usize,
    /// "downloading", "paused", "completed", "error", "canceled", "blocked_risk"
    pub status: String,
    pub error: Option<String>,
    #[serde(default)]
    pub risk_reason: Option<String>,
    pub created_at: String,
    pub supports_range: bool,
}

fn default_true() -> bool {
    true
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_accent() -> String {
    "emerald".to_string()
}

fn default_translate_lang() -> String {
    "pt".to_string()
}

fn default_ui_language() -> String {
    "pt-BR".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSettings {
    /// "google", "duckduckgo", "brave"
    pub search_engine: String,
    pub auto_suspend_secs: u64,
    pub download_threads: usize,
    pub download_dir: String,
    pub show_bookmarks_bar: bool,
    pub cosmetic_filtering: bool,
    pub block_trackers: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default)]
    pub vertical_tabs: bool,
    #[serde(default = "default_true")]
    pub restore_session: bool,
    #[serde(default = "default_true")]
    pub accelerated_downloads: bool,
    #[serde(default = "default_true")]
    pub block_cookie_banners: bool,
    #[serde(default = "default_true")]
    pub strip_tracking_params: bool,
    #[serde(default = "default_true")]
    pub sponsorblock_enabled: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub update_manifest_url: String,
    #[serde(default = "default_translate_lang")]
    pub translate_target_lang: String,
    #[serde(default = "default_ui_language")]
    pub ui_language: String,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        let download_dir = dirs::download_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("C:\\Downloads"))
            .to_string_lossy()
            .to_string();
        Self {
            search_engine: "google".to_string(),
            auto_suspend_secs: 180,
            download_threads: 8,
            download_dir,
            show_bookmarks_bar: false,
            cosmetic_filtering: true,
            block_trackers: true,
            theme: default_theme(),
            accent_color: default_accent(),
            vertical_tabs: false,
            restore_session: true,
            accelerated_downloads: true,
            block_cookie_banners: true,
            strip_tracking_params: true,
            sponsorblock_enabled: true,
            auto_check_updates: true,
            update_manifest_url: String::new(),
            translate_target_lang: default_translate_lang(),
            ui_language: default_ui_language(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum UiCommand {
    Init,
    NewTab {
        url: Option<String>,
        #[serde(default)]
        incognito: bool,
    },
    CloseTab {
        id: String,
    },
    SwitchTab {
        id: String,
    },
    ReorderTab {
        from_id: String,
        to_id: String,
    },
    ToggleMuteTab {
        id: String,
    },
    SetTabVolume {
        id: String,
        volume: u16,
    },
    ReopenClosedTab,
    DuplicateTab {
        id: String,
    },
    TogglePinTab {
        id: String,
    },
    Navigate {
        tab_id: String,
        input: String,
    },
    GoBack {
        tab_id: String,
    },
    GoForward {
        tab_id: String,
    },
    Reload {
        tab_id: String,
    },
    Stop {
        tab_id: String,
    },
    SuspendTab {
        tab_id: String,
    },
    ZoomSet {
        tab_id: String,
        factor: f64,
    },
    FindInPage {
        tab_id: String,
        query: String,
        #[serde(default)]
        backwards: bool,
    },
    FindClear {
        tab_id: String,
    },
    ToggleFullscreen,
    // Tela Dividida (Split View)
    ToggleSplitView {
        tab_id: Option<String>,
    },
    SwapSplitView,
    CloseSplitView,
    // Espaços de Trabalho (Workspaces)
    SwitchWorkspace {
        id: String,
    },
    CreateWorkspace {
        name: String,
    },
    DeleteWorkspace {
        id: String,
    },
    // Ferramentas sob demanda leves
    CaptureScreenshot {
        tab_id: String,
    },
    TogglePictureInPicture {
        tab_id: String,
    },
    SaveNotes {
        text: String,
    },
    SetSidebar {
        panel: Option<String>,
    },
    SetOverlayOpen {
        open: bool,
    },
    SetTopOffset {
        height: i32,
    },
    SetLeftOffset {
        width: i32,
    },
    SetVerticalTabs {
        enabled: bool,
    },
    SetTheme {
        theme: String,
        accent_color: String,
    },
    SetLanguage {
        lang: String,
    },
    SetAdblockGlobal {
        enabled: bool,
    },
    SetAdblockSiteAllow {
        domain: String,
        allowed: bool,
    },
    AddCustomAdblockDomain {
        domain: String,
    },
    RemoveCustomAdblockDomain {
        domain: String,
    },
    UpdateAdblockLists,
    DownloadStartUrl {
        url: String,
        threads: Option<usize>,
    },
    DownloadPause {
        id: String,
    },
    DownloadResume {
        id: String,
    },
    DownloadCancel {
        id: String,
    },
    DownloadBypassRisk {
        id: String,
    },
    DownloadRemoveItem {
        id: String,
    },
    DownloadOpenFile {
        id: String,
    },
    DownloadOpenFolder {
        id: String,
    },
    DownloadClearCompleted,
    HistoryClear {
        scope: String,
    },
    HistoryDelete {
        id: String,
    },
    BookmarkToggle {
        url: String,
        title: String,
    },
    BookmarkDelete {
        url: String,
    },
    TopSiteRemove {
        url: String,
    },
    SettingsSave {
        settings: BrowserSettings,
    },
    SetSearchEngine {
        engine: String,
    },
    CompleteOnboarding,
    RefreshDetectedBrowsers,
    ImportFromBrowser {
        browser_id: String,
        import_bookmarks: bool,
        import_history: bool,
        #[serde(default)]
        complete_onboarding: bool,
    },
    ImportBookmarksHtml {
        html: String,
        #[serde(default)]
        complete_onboarding: bool,
    },
    OpenDevTools {
        tab_id: String,
    },
    // v1.4 — Múltiplas janelas, Barra de favoritos, Modo escuro por site, Tradução, Permissões, Senhas, Backup e Atualizações
    NewWindow {
        url: Option<String>,
    },
    MoveTabToNewWindow {
        id: String,
    },
    ToggleBookmarksBar,
    ToggleSiteDarkMode {
        domain: String,
    },
    TranslatePage {
        tab_id: String,
        target_lang: String,
    },
    RestorePageTranslation {
        tab_id: String,
    },
    ClearBrowsingData {
        range: String,
        clear_history: bool,
        clear_cache: bool,
        clear_cookies: bool,
    },
    SetSitePermission {
        domain: String,
        kind: String,
        state: String,
    },
    ClearSitePermissions {
        domain: String,
    },
    PasswordSave {
        domain: String,
        url: String,
        username: String,
        password: String,
    },
    PasswordDelete {
        id: String,
    },
    PasswordFillOnTab {
        tab_id: String,
        username: String,
        password: String,
    },
    PasswordImportCsv {
        csv: String,
    },
    ExportBackup,
    ImportBackup {
        json: String,
    },
    CheckForUpdates,
    InstallUpdate,
    PrintPage {
        tab_id: String,
    },
    OpenDefaultBrowserSettings,
    ProceedBlockedUrl {
        tab_id: String,
        url: String,
    },
    ScriptDialogRespond {
        id: String,
        accept: bool,
        result_text: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum BackendEvent {
    FullState {
        tabs: Vec<TabInfo>,
        active_tab_id: String,
        split_tab_id: Option<String>,
        workspaces: Vec<WorkspaceInfo>,
        active_workspace_id: String,
        adblock: AdblockState,
        downloads: Vec<DownloadItem>,
        history: Vec<HistoryItem>,
        bookmarks: Vec<BookmarkItem>,
        top_sites: Vec<TopSiteItem>,
        settings: BrowserSettings,
        notes: String,
        dark_sites: Vec<String>,
        site_permissions: HashMap<String, SitePermissions>,
        passwords: Vec<PasswordEntryView>,
        update_status: UpdateStatus,
        app_version: String,
        fullscreen: bool,
        onboarding_done: bool,
        detected_browsers: Vec<DetectedBrowser>,
    },
    TabsUpdated {
        tabs: Vec<TabInfo>,
        active_tab_id: String,
        split_tab_id: Option<String>,
        workspaces: Vec<WorkspaceInfo>,
        active_workspace_id: String,
        adblock: AdblockState,
    },
    AdblockUpdated {
        adblock: AdblockState,
    },
    DownloadsUpdated {
        downloads: Vec<DownloadItem>,
    },
    HistoryUpdated {
        history: Vec<HistoryItem>,
        top_sites: Vec<TopSiteItem>,
    },
    BookmarksUpdated {
        bookmarks: Vec<BookmarkItem>,
    },
    SettingsUpdated {
        settings: BrowserSettings,
    },
    FullscreenChanged {
        fullscreen: bool,
    },
    OnboardingUpdated {
        onboarding_done: bool,
    },
    DetectedBrowsersUpdated {
        browsers: Vec<DetectedBrowser>,
    },
    ImportCompleted {
        summary: ImportSummary,
    },
    DarkSitesUpdated {
        dark_sites: Vec<String>,
    },
    PermissionsUpdated {
        site_permissions: HashMap<String, SitePermissions>,
    },
    PasswordsUpdated {
        passwords: Vec<PasswordEntryView>,
    },
    UpdateStatusChanged {
        status: UpdateStatus,
    },
    PasswordPrompt {
        domain: String,
        url: String,
        username: String,
        password: String,
        is_update: bool,
    },
    ScriptDialogRequested {
        id: String,
        kind: String,
        domain: String,
        message: String,
        default_text: String,
    },
    Toast {
        kind: String,
        message: String,
    },
}
