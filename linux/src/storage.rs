use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use chrono::Local;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::adblock::{extract_domain, normalize_domain};
use crate::protocol::{
    BookmarkItem, BrowserSettings, DownloadItem, HistoryItem, PasswordEntryView, SitePermissions,
    TopSiteItem, WorkspaceInfo,
};
use crate::security;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPassword {
    pub id: String,
    pub domain: String,
    pub url: String,
    pub username: String,
    /// Criptografado com chave local protegida (0600) + Encrypt-then-MAC (SHA-256-CTR + HMAC-SHA256).
    pub password_enc: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AegisBackup {
    pub format: String,
    pub version: String,
    pub exported_at: String,
    #[serde(default)]
    pub bookmarks: Vec<BookmarkItem>,
    #[serde(default)]
    pub top_sites: Vec<TopSiteItem>,
    #[serde(default)]
    pub settings: BrowserSettings,
    #[serde(default)]
    pub workspaces: Vec<WorkspaceInfo>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub adblock_allowed_sites: Vec<String>,
    #[serde(default)]
    pub adblock_custom_domains: Vec<String>,
    #[serde(default)]
    pub dark_sites: Vec<String>,
    #[serde(default)]
    pub site_permissions: HashMap<String, SitePermissions>,
}

fn default_workspaces() -> Vec<WorkspaceInfo> {
    vec![
        WorkspaceInfo {
            id: "default".to_string(),
            name: "Pessoal".to_string(),
        },
        WorkspaceInfo {
            id: "work".to_string(),
            name: "Trabalho".to_string(),
        },
        WorkspaceInfo {
            id: "study".to_string(),
            name: "Estudos".to_string(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistentData {
    #[serde(default)]
    pub history: Vec<HistoryItem>,
    #[serde(default)]
    pub bookmarks: Vec<BookmarkItem>,
    #[serde(default)]
    pub top_sites: Vec<TopSiteItem>,
    #[serde(default)]
    pub settings: BrowserSettings,
    #[serde(default)]
    pub adblock_total: u64,
    #[serde(default)]
    pub adblock_bytes_saved: u64,
    #[serde(default)]
    pub adblock_time_saved_ms: u64,
    #[serde(default)]
    pub adblock_allowed_sites: Vec<String>,
    #[serde(default)]
    pub adblock_custom_domains: Vec<String>,
    #[serde(default)]
    pub session_urls: Vec<String>,
    #[serde(default)]
    pub onboarding_done: bool,
    #[serde(default = "default_workspaces")]
    pub workspaces: Vec<WorkspaceInfo>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub dark_sites: Vec<String>,
    #[serde(default)]
    pub site_permissions: HashMap<String, SitePermissions>,
    #[serde(default)]
    pub passwords: Vec<StoredPassword>,
    #[serde(default)]
    pub downloads_history: Vec<DownloadItem>,
}

impl Default for PersistentData {
    fn default() -> Self {
        Self {
            history: Vec::new(),
            bookmarks: vec![
                BookmarkItem {
                    url: "https://www.google.com".to_string(),
                    title: "Google".to_string(),
                    created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
                },
                BookmarkItem {
                    url: "https://www.youtube.com".to_string(),
                    title: "YouTube".to_string(),
                    created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
                },
                BookmarkItem {
                    url: "https://github.com".to_string(),
                    title: "GitHub".to_string(),
                    created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
                },
            ],
            top_sites: vec![
                TopSiteItem {
                    url: "https://www.youtube.com".to_string(),
                    title: "YouTube".to_string(),
                    domain: "youtube.com".to_string(),
                    visits: 10,
                    pinned: false,
                },
                TopSiteItem {
                    url: "https://www.twitch.tv".to_string(),
                    title: "Twitch".to_string(),
                    domain: "twitch.tv".to_string(),
                    visits: 8,
                    pinned: false,
                },
                TopSiteItem {
                    url: "https://www.reddit.com".to_string(),
                    title: "Reddit".to_string(),
                    domain: "reddit.com".to_string(),
                    visits: 6,
                    pinned: false,
                },
                TopSiteItem {
                    url: "https://store.steampowered.com".to_string(),
                    title: "Steam".to_string(),
                    domain: "steampowered.com".to_string(),
                    visits: 5,
                    pinned: false,
                },
                TopSiteItem {
                    url: "https://github.com".to_string(),
                    title: "GitHub".to_string(),
                    domain: "github.com".to_string(),
                    visits: 4,
                    pinned: false,
                },
                TopSiteItem {
                    url: "https://web.whatsapp.com".to_string(),
                    title: "WhatsApp Web".to_string(),
                    domain: "whatsapp.com".to_string(),
                    visits: 3,
                    pinned: false,
                },
            ],
            settings: BrowserSettings::default(),
            adblock_total: 0,
            adblock_bytes_saved: 0,
            adblock_time_saved_ms: 0,
            adblock_allowed_sites: Vec::new(),
            adblock_custom_domains: Vec::new(),
            session_urls: Vec::new(),
            onboarding_done: false,
            workspaces: default_workspaces(),
            notes: String::new(),
            dark_sites: Vec::new(),
            site_permissions: HashMap::new(),
            passwords: Vec::new(),
            downloads_history: Vec::new(),
        }
    }
}

pub struct Storage {
    pub data_dir: PathBuf,
    file_path: PathBuf,
    data: RwLock<PersistentData>,
}

impl Storage {
    pub fn load() -> Self {
        let data_dir = std::env::var("AEGIS_DATA_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::data_local_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("AegisBrowser")
            });
        let _ = fs::create_dir_all(&data_dir);
        let file_path = data_dir.join("aegis_data.json");

        let parsed = fs::read_to_string(&file_path)
            .ok()
            .and_then(|s| serde_json::from_str::<PersistentData>(&s).ok())
            .unwrap_or_default();

        Self {
            data_dir,
            file_path,
            data: RwLock::new(parsed),
        }
    }

    pub fn snapshot(&self) -> PersistentData {
        self.data.read().clone()
    }

    pub fn save_to_disk(&self) {
        let snap = self.data.read().clone();
        if let Ok(json) = serde_json::to_string_pretty(&snap) {
            let tmp = self.file_path.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &self.file_path);
            }
        }
    }

    pub fn record_visit(&self, url: &str, title: &str) {
        if url.starts_with("aegis://") || url.starts_with("about:") || url.is_empty() {
            return;
        }
        let now = Local::now();
        let display_title = if title.trim().is_empty() {
            extract_domain(url)
        } else {
            title.trim().to_string()
        };

        {
            let mut d = self.data.write();
            let skip = d
                .history
                .first()
                .map(|h| h.url == url && (now.timestamp() - h.timestamp).abs() < 4)
                .unwrap_or(false);
            if !skip {
                d.history.insert(
                    0,
                    HistoryItem {
                        id: Uuid::new_v4().to_string(),
                        url: url.to_string(),
                        title: display_title.clone(),
                        visited_at: now.format("%d/%m/%Y %H:%M").to_string(),
                        timestamp: now.timestamp(),
                    },
                );
                if d.history.len() > 1500 {
                    d.history.truncate(1500);
                }
            }

            let domain = extract_domain(url);
            if !domain.is_empty() {
                if let Some(site) = d.top_sites.iter_mut().find(|s| s.domain == domain) {
                    site.visits += 1;
                    site.url = url.to_string();
                    if !title.trim().is_empty() {
                        site.title = shorten_title(&display_title);
                    }
                } else {
                    d.top_sites.push(TopSiteItem {
                        url: url.to_string(),
                        title: shorten_title(&display_title),
                        domain,
                        visits: 1,
                        pinned: false,
                    });
                }
                d.top_sites.sort_by(|a, b| {
                    b.pinned
                        .cmp(&a.pinned)
                        .then_with(|| b.visits.cmp(&a.visits))
                });
                if d.top_sites.len() > 12 {
                    d.top_sites.truncate(12);
                }
            }
        }
        self.save_to_disk();
    }

    pub fn clear_history(&self, scope: &str) {
        let now_ts = Local::now().timestamp();
        {
            let mut d = self.data.write();
            match scope {
                "hour" => d.history.retain(|h| now_ts - h.timestamp > 3600),
                "day" => d.history.retain(|h| now_ts - h.timestamp > 86400),
                _ => d.history.clear(),
            }
        }
        self.save_to_disk();
    }

    pub fn delete_history_item(&self, id: &str) {
        self.data.write().history.retain(|h| h.id != id);
        self.save_to_disk();
    }

    pub fn toggle_bookmark(&self, url: &str, title: &str) -> bool {
        let added = {
            let mut d = self.data.write();
            if let Some(pos) = d.bookmarks.iter().position(|b| b.url == url) {
                d.bookmarks.remove(pos);
                false
            } else {
                d.bookmarks.insert(
                    0,
                    BookmarkItem {
                        url: url.to_string(),
                        title: if title.trim().is_empty() {
                            extract_domain(url)
                        } else {
                            title.trim().to_string()
                        },
                        created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
                    },
                );
                true
            }
        };
        self.save_to_disk();
        added
    }

    pub fn delete_bookmark(&self, url: &str) {
        self.data.write().bookmarks.retain(|b| b.url != url);
        self.save_to_disk();
    }

    pub fn remove_top_site(&self, url: &str) {
        self.data.write().top_sites.retain(|s| s.url != url);
        self.save_to_disk();
    }

    pub fn save_settings(&self, settings: BrowserSettings) {
        self.data.write().settings = settings;
        self.save_to_disk();
    }

    pub fn save_session_urls(&self, urls: Vec<String>) {
        self.data.write().session_urls = urls;
        self.save_to_disk();
    }

    pub fn set_onboarding_done(&self, done: bool) {
        self.data.write().onboarding_done = done;
        self.save_to_disk();
    }

    pub fn save_notes(&self, text: String) {
        self.data.write().notes = text;
        self.save_to_disk();
    }

    pub fn save_downloads_history(&self, mut list: Vec<DownloadItem>) {
        if list.len() > 100 {
            list.truncate(100);
        }
        // Só grava em disco quando a lista/status realmente mudar (evita I/O repetido a cada tick de velocidade)
        let changed = {
            let mut d = self.data.write();
            let same_shape = d.downloads_history.len() == list.len()
                && d.downloads_history
                    .iter()
                    .zip(list.iter())
                    .all(|(a, b)| a.id == b.id && a.status == b.status && a.total_bytes == b.total_bytes);
            if same_shape {
                false
            } else {
                d.downloads_history = list;
                true
            }
        };
        if changed {
            self.save_to_disk();
        }
    }

    pub fn add_workspace(&self, name: &str) -> WorkspaceInfo {
        let ws = WorkspaceInfo {
            id: Uuid::new_v4().to_string(),
            name: name.trim().to_string(),
        };
        self.data.write().workspaces.push(ws.clone());
        self.save_to_disk();
        ws
    }

    pub fn delete_workspace(&self, id: &str) {
        if id == "default" {
            return;
        }
        self.data.write().workspaces.retain(|w| w.id != id);
        self.save_to_disk();
    }

    pub fn merge_imported_data(
        &self,
        bookmarks: Vec<BookmarkItem>,
        history: Vec<HistoryItem>,
        top_sites: Vec<TopSiteItem>,
    ) -> (usize, usize, usize) {
        let mut bm_added = 0usize;
        let mut hist_added = 0usize;
        let mut sites_added = 0usize;

        {
            let mut d = self.data.write();

            for b in bookmarks {
                if !d.bookmarks.iter().any(|existing| existing.url == b.url) {
                    d.bookmarks.push(b);
                    bm_added += 1;
                }
            }

            for h in history {
                if !d.history.iter().any(|existing| existing.url == h.url) {
                    d.history.push(h);
                    hist_added += 1;
                }
            }
            if d.history.len() > 1500 {
                d.history.truncate(1500);
            }

            for s in top_sites {
                if let Some(existing) = d.top_sites.iter_mut().find(|e| e.domain == s.domain) {
                    existing.visits = existing.visits.max(s.visits);
                } else {
                    d.top_sites.push(s);
                    sites_added += 1;
                }
            }
            d.top_sites.sort_by(|a, b| {
                b.pinned
                    .cmp(&a.pinned)
                    .then_with(|| b.visits.cmp(&a.visits))
            });
            if d.top_sites.len() > 12 {
                d.top_sites.truncate(12);
            }
        }

        self.save_to_disk();
        (bm_added, hist_added, sites_added)
    }

    pub fn sync_adblock(
        &self,
        total: u64,
        bytes: u64,
        time_ms: u64,
        allowed: Vec<String>,
        custom: Vec<String>,
    ) {
        {
            let mut d = self.data.write();
            d.adblock_total = total;
            d.adblock_bytes_saved = bytes;
            d.adblock_time_saved_ms = time_ms;
            d.adblock_allowed_sites = allowed;
            d.adblock_custom_domains = custom;
        }
        self.save_to_disk();
    }

    // ===== MODO ESCURO POR SITE =====
    pub fn toggle_dark_site(&self, domain: &str) -> bool {
        let clean = normalize_domain(domain);
        if clean.is_empty() {
            return false;
        }
        let enabled = {
            let mut d = self.data.write();
            if let Some(pos) = d.dark_sites.iter().position(|x| x == &clean) {
                d.dark_sites.remove(pos);
                false
            } else {
                d.dark_sites.push(clean);
                true
            }
        };
        self.save_to_disk();
        enabled
    }

    pub fn is_dark_site(&self, domain: &str) -> bool {
        let clean = normalize_domain(domain);
        if clean.is_empty() {
            return false;
        }
        self.data.read().dark_sites.iter().any(|x| x == &clean)
    }

    // ===== CONTROLE DE PERMISSÕES POR SITE (padrão "ask", nunca bloqueia pop-ups por padrão) =====
    pub fn set_site_permission(&self, domain: &str, kind: &str, state: &str) {
        let clean = normalize_domain(domain);
        if clean.is_empty() {
            return;
        }
        let normalized_state = match state {
            "allow" | "deny" => state.to_string(),
            _ => "ask".to_string(),
        };
        {
            let mut d = self.data.write();
            let entry = d.site_permissions.entry(clean.clone()).or_default();
            match kind {
                "notifications" => entry.notifications = normalized_state,
                "camera" => entry.camera = normalized_state,
                "microphone" => entry.microphone = normalized_state,
                "geolocation" => entry.geolocation = normalized_state,
                _ => {}
            }
            if entry.notifications == "ask"
                && entry.camera == "ask"
                && entry.microphone == "ask"
                && entry.geolocation == "ask"
            {
                d.site_permissions.remove(&clean);
            }
        }
        self.save_to_disk();
    }

    pub fn clear_site_permissions(&self, domain: &str) {
        let clean = normalize_domain(domain);
        self.data.write().site_permissions.remove(&clean);
        self.save_to_disk();
    }

    pub fn get_site_permission(&self, domain: &str, kind: &str) -> String {
        let clean = normalize_domain(domain);
        if clean.is_empty() {
            return "ask".to_string();
        }
        let d = self.data.read();
        let Some(p) = d.site_permissions.get(&clean) else {
            return "ask".to_string();
        };
        match kind {
            "notifications" => p.notifications.clone(),
            "camera" => p.camera.clone(),
            "microphone" => p.microphone.clone(),
            "geolocation" => p.geolocation.clone(),
            _ => "ask".to_string(),
        }
    }

    // ===== COFRE DE SENHAS (CRIPTOGRAFADO COM CHAVE LOCAL 0600 + HMAC-SHA256) =====
    pub fn list_passwords(&self) -> Vec<PasswordEntryView> {
        let key = load_or_create_vault_key(&self.data_dir);
        let list = self.data.read().passwords.clone();
        list.into_iter()
            .filter_map(|p| {
                let plain = vault_decrypt_from_hex(&key, &p.password_enc).unwrap_or_default();
                if plain.is_empty() && !p.password_enc.is_empty() {
                    return None;
                }
                Some(PasswordEntryView {
                    id: p.id,
                    domain: p.domain,
                    url: p.url,
                    username: p.username,
                    password: plain,
                    updated_at: p.updated_at,
                })
            })
            .collect()
    }

    pub fn save_password(&self, domain: String, url: String, username: String, password: String) {
        let clean_dom = normalize_domain(if domain.trim().is_empty() { &url } else { &domain });
        let user = username.trim().to_string();
        if clean_dom.is_empty() || user.is_empty() || password.is_empty() {
            return;
        }
        let key = load_or_create_vault_key(&self.data_dir);
        let Ok(enc) = vault_encrypt_to_hex(&key, &password) else {
            return;
        };
        let now = Local::now().format("%d/%m/%Y %H:%M").to_string();
        {
            let mut d = self.data.write();
            if let Some(existing) = d
                .passwords
                .iter_mut()
                .find(|p| p.domain == clean_dom && p.username.eq_ignore_ascii_case(&user))
            {
                existing.password_enc = enc;
                if !url.trim().is_empty() {
                    existing.url = url;
                }
                existing.updated_at = now;
            } else {
                d.passwords.insert(
                    0,
                    StoredPassword {
                        id: Uuid::new_v4().to_string(),
                        domain: clean_dom,
                        url,
                        username: user,
                        password_enc: enc,
                        updated_at: now,
                    },
                );
            }
        }
        self.save_to_disk();
    }

    pub fn delete_password(&self, id: &str) {
        self.data.write().passwords.retain(|p| p.id != id);
        self.save_to_disk();
    }

    /// Importa senhas de arquivos CSV padrão (Chrome, Edge, Brave, Firefox).
    pub fn import_passwords_csv(&self, csv: &str) -> usize {
        let mut lines = csv.lines();
        let Some(header_line) = lines.next() else {
            return 0;
        };
        let headers: Vec<String> = parse_csv_line(header_line)
            .into_iter()
            .map(|h| h.trim().to_lowercase())
            .collect();

        let url_idx = headers.iter().position(|h| h == "url" || h == "origin_url");
        let user_idx = headers.iter().position(|h| h == "username" || h == "login");
        let pass_idx = headers.iter().position(|h| h == "password");
        let name_idx = headers.iter().position(|h| h == "name" || h == "title");

        let (Some(ui), Some(pi)) = (user_idx, pass_idx) else {
            return 0;
        };

        let mut added = 0usize;
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let cols = parse_csv_line(line);
            let url = url_idx.and_then(|i| cols.get(i)).cloned().unwrap_or_default();
            let name = name_idx.and_then(|i| cols.get(i)).cloned().unwrap_or_default();
            let user = cols.get(ui).cloned().unwrap_or_default();
            let pass = cols.get(pi).cloned().unwrap_or_default();
            let dom = extract_domain(&url);
            let dom_final = if dom.is_empty() { normalize_domain(&name) } else { dom };
            if !dom_final.is_empty() && !user.trim().is_empty() && !pass.is_empty() {
                self.save_password(dom_final, url, user, pass);
                added += 1;
            }
        }
        added
    }

    // ===== BACKUP E RESTAURAÇÃO DO AEGIS (.json) =====
    pub fn export_backup_to_downloads(&self) -> Result<PathBuf, String> {
        let snap = self.snapshot();
        let backup = AegisBackup {
            format: "aegis-backup".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            exported_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
            bookmarks: snap.bookmarks,
            top_sites: snap.top_sites,
            settings: snap.settings.clone(),
            workspaces: snap.workspaces,
            notes: snap.notes,
            adblock_allowed_sites: snap.adblock_allowed_sites,
            adblock_custom_domains: snap.adblock_custom_domains,
            dark_sites: snap.dark_sites,
            site_permissions: snap.site_permissions,
        };
        let json = serde_json::to_string_pretty(&backup)
            .map_err(|e| format!("Falha ao serializar backup: {e}"))?;
        let dir = PathBuf::from(&snap.settings.download_dir);
        let _ = fs::create_dir_all(&dir);
        let filename = format!("aegis-backup-{}.json", Local::now().format("%Y%m%d-%H%M%S"));
        let path = dir.join(filename);
        fs::write(&path, json).map_err(|e| format!("Falha ao gravar arquivo: {e}"))?;
        Ok(path)
    }

    pub fn import_backup_json(&self, raw: &str) -> Result<String, String> {
        if raw.len() > 2 * 1024 * 1024 {
            return Err("Arquivo de backup excede o limite seguro de 2 MB.".to_string());
        }
        let mut parsed: AegisBackup = serde_json::from_str(raw)
            .map_err(|_| "Arquivo de backup inválido ou corrompido.".to_string())?;
        if parsed.format != "aegis-backup" {
            return Err("Este JSON não é um arquivo de backup do Aegis Browser.".to_string());
        }

        // Sanitização de segurança do backup (bloqueia esquemas perigosos e sequestro de update URL)
        parsed
            .bookmarks
            .retain(|b| security::is_safe_web_url(&b.url, false));
        parsed
            .top_sites
            .retain(|s| security::is_safe_web_url(&s.url, false));
        if !parsed.settings.update_manifest_url.trim().is_empty()
            && security::validate_https_remote_url(&parsed.settings.update_manifest_url).is_err()
        {
            parsed.settings.update_manifest_url.clear();
        }
        let dl_low = parsed.settings.download_dir.to_ascii_lowercase();
        let bad_sys_dir = dl_low.starts_with("/etc")
            || dl_low.starts_with("/usr")
            || dl_low.starts_with("/bin")
            || dl_low.starts_with("/sbin")
            || dl_low.starts_with("/boot")
            || dl_low.starts_with("/sys")
            || dl_low.starts_with("/proc")
            || dl_low.contains("\\windows\\")
            || dl_low.contains("\\system32");
        if bad_sys_dir {
            parsed.settings.download_dir = BrowserSettings::default().download_dir;
        }

        let bm_count = parsed.bookmarks.len();
        let ws_count = parsed.workspaces.len();
        {
            let mut d = self.data.write();
            if !parsed.bookmarks.is_empty() {
                d.bookmarks = parsed.bookmarks;
            }
            if !parsed.top_sites.is_empty() {
                d.top_sites = parsed.top_sites;
            }
            d.settings = parsed.settings;
            if !parsed.workspaces.is_empty() {
                d.workspaces = parsed.workspaces;
            }
            d.notes = parsed.notes;
            d.adblock_allowed_sites = parsed.adblock_allowed_sites;
            d.adblock_custom_domains = parsed.adblock_custom_domains;
            d.dark_sites = parsed.dark_sites;
            d.site_permissions = parsed.site_permissions;
        }
        self.save_to_disk();
        Ok(format!(
            "Backup restaurado ({bm_count} favoritos, {ws_count} espaços e configurações)."
        ))
    }
}

/// Carrega ou gera uma chave mestra aleatória de 256 bits em `<data_dir>/.vault.key`
/// com permissão POSIX `0600` (somente o dono da conta Linux pode ler).
fn load_or_create_vault_key(data_dir: &std::path::Path) -> [u8; 32] {
    let key_path = data_dir.join(".vault.key");
    if let Ok(bytes) = fs::read(&key_path) {
        if bytes.len() == 32 {
            let mut k = [0u8; 32];
            k.copy_from_slice(&bytes);
            return k;
        }
    }
    let _ = fs::create_dir_all(data_dir);
    let mut seed = Vec::with_capacity(64);
    seed.extend_from_slice(Uuid::new_v4().as_bytes());
    seed.extend_from_slice(Uuid::new_v4().as_bytes());
    seed.extend_from_slice(Uuid::new_v4().as_bytes());
    let key = security::sha256_raw(&seed);
    let _ = fs::write(&key_path, key);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
    }
    key
}

/// Cifra senha com IV aleatório de 128 bits + keystream SHA-256-CTR + tag HMAC-SHA256 (Encrypt-then-MAC).
fn vault_encrypt_to_hex(master_key: &[u8; 32], plain: &str) -> Result<String, ()> {
    let iv = *Uuid::new_v4().as_bytes();
    let enc_key = security::hmac_sha256(master_key, b"aegis-linux-vault-enc-v1");
    let mac_key = security::hmac_sha256(master_key, b"aegis-linux-vault-mac-v1");

    let plain_bytes = plain.as_bytes();
    let mut cipher = vec![0u8; plain_bytes.len()];
    let mut counter: u32 = 0;
    let mut offset = 0;
    while offset < plain_bytes.len() {
        let mut blk_in = [0u8; 20];
        blk_in[..16].copy_from_slice(&iv);
        blk_in[16..20].copy_from_slice(&counter.to_be_bytes());
        let ks = security::hmac_sha256(&enc_key, &blk_in);
        let take = (plain_bytes.len() - offset).min(32);
        for i in 0..take {
            cipher[offset + i] = plain_bytes[offset + i] ^ ks[i];
        }
        offset += take;
        counter = counter.wrapping_add(1);
    }

    let mut mac_in = Vec::with_capacity(16 + cipher.len());
    mac_in.extend_from_slice(&iv);
    mac_in.extend_from_slice(&cipher);
    let tag = security::hmac_sha256(&mac_key, &mac_in);

    let mut blob = Vec::with_capacity(16 + 32 + cipher.len());
    blob.extend_from_slice(&iv);
    blob.extend_from_slice(&tag);
    blob.extend_from_slice(&cipher);

    let mut hex = String::with_capacity(blob.len() * 2);
    for b in blob {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

/// Verifica HMAC-SHA256 em tempo constante antes de decifrar.
fn vault_decrypt_from_hex(master_key: &[u8; 32], hex: &str) -> Result<String, ()> {
    if hex.len() < 96 || hex.len() % 2 != 0 {
        return Err(());
    }
    let mut blob = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| ())?;
        blob.push(byte);
    }
    let iv = &blob[0..16];
    let tag = &blob[16..48];
    let cipher = &blob[48..];

    let enc_key = security::hmac_sha256(master_key, b"aegis-linux-vault-enc-v1");
    let mac_key = security::hmac_sha256(master_key, b"aegis-linux-vault-mac-v1");

    let mut mac_in = Vec::with_capacity(16 + cipher.len());
    mac_in.extend_from_slice(iv);
    mac_in.extend_from_slice(cipher);
    let expected = security::hmac_sha256(&mac_key, &mac_in);

    let mut diff = 0u8;
    for i in 0..32 {
        diff |= tag[i] ^ expected[i];
    }
    if diff != 0 {
        return Err(());
    }

    let mut plain = vec![0u8; cipher.len()];
    let mut counter: u32 = 0;
    let mut offset = 0;
    while offset < cipher.len() {
        let mut blk_in = [0u8; 20];
        blk_in[..16].copy_from_slice(iv);
        blk_in[16..20].copy_from_slice(&counter.to_be_bytes());
        let ks = security::hmac_sha256(&enc_key, &blk_in);
        let take = (cipher.len() - offset).min(32);
        for i in 0..take {
            plain[offset + i] = cipher[offset + i] ^ ks[i];
        }
        offset += take;
        counter = counter.wrapping_add(1);
    }
    String::from_utf8(plain).map_err(|_| ())
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == ',' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_encrypts_authenticates_and_decrypts_passwords_cleanly() {
        let key = security::sha256_raw(b"test-linux-vault-master-key");
        let secret = "S3nh@Forte!Aegis#Linux#2026";
        let hex = vault_encrypt_to_hex(&key, secret).expect("vault encrypt");
        assert_ne!(hex, secret);
        let plain = vault_decrypt_from_hex(&key, &hex).expect("vault decrypt");
        assert_eq!(plain, secret);
        // Adulterar 1 byte deve falhar na verificação HMAC
        let mut tampered = hex.clone().into_bytes();
        tampered[0] = if tampered[0] == b'a' { b'b' } else { b'a' };
        let tampered_str = String::from_utf8(tampered).unwrap();
        assert!(vault_decrypt_from_hex(&key, &tampered_str).is_err());
    }

    #[test]
    fn parses_quoted_csv_password_rows() {
        let row = r#"Google,"https://accounts.google.com",user@example.com,"pass,with""quotes""#;
        let cols = parse_csv_line(row);
        assert_eq!(cols.len(), 4);
        assert_eq!(cols[1], "https://accounts.google.com");
        assert_eq!(cols[2], "user@example.com");
        assert_eq!(cols[3], r#"pass,with"quotes"#);
    }

    #[test]
    fn rejects_xss_and_http_update_hijack_in_backup_import() {
        let tmp = std::env::temp_dir().join(format!("aegis_sec_test_{}", Uuid::new_v4()));
        let _ = fs::create_dir_all(&tmp);
        let st = Storage {
            data_dir: tmp.clone(),
            file_path: tmp.join("aegis_data.json"),
            data: RwLock::new(PersistentData::default()),
        };
        let malicious = r#"{
            "format": "aegis-backup",
            "version": "1.4.0",
            "exported_at": "28/12/2026 12:00",
            "bookmarks": [
                {"url": "javascript:alert(1)", "title": "XSS", "created_at": ""},
                {"url": "https://github.com", "title": "GitHub", "created_at": ""}
            ],
            "settings": {
                "search_engine": "google",
                "auto_suspend_secs": 180,
                "download_threads": 8,
                "download_dir": "C:\\Windows\\System32",
                "show_bookmarks_bar": false,
                "cosmetic_filtering": true,
                "block_trackers": true,
                "update_manifest_url": "http://127.0.0.1/evil.json"
            }
        }"#;
        let res = st.import_backup_json(malicious);
        assert!(res.is_ok());
        let snap = st.snapshot();
        assert_eq!(snap.bookmarks.len(), 1);
        assert_eq!(snap.bookmarks[0].url, "https://github.com");
        assert!(snap.settings.update_manifest_url.is_empty());
        assert!(!snap.settings.download_dir.to_ascii_lowercase().contains("system32"));
        let _ = fs::remove_dir_all(&tmp);
    }
}

fn shorten_title(t: &str) -> String {
    let trimmed = t.trim();
    if trimmed.chars().count() > 22 {
        let s: String = trimmed.chars().take(20).collect();
        format!("{s}…")
    } else {
        trimmed.to_string()
    }
}
