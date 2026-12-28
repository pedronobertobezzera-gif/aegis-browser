use std::collections::{HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use chrono::Local;
use futures_util::StreamExt;
use parking_lot::Mutex;
use uuid::Uuid;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::protocol::DownloadItem;
use crate::security;

struct DownloadControl {
    paused: Arc<AtomicBool>,
    canceled: Arc<AtomicBool>,
    downloaded: Arc<AtomicU64>,
    threads: usize,
    url: String,
    file_path: PathBuf,
    cookie_header: Option<String>,
    referer: Option<String>,
}

/// Motor de Download Acelerado Multi-Conexão (estilo IDM/FDM embutido no navegador).
/// Divide arquivos grandes em até 8 conexões paralelas usando HTTP Range Requests.
pub struct DownloadManager {
    items: Arc<Mutex<Vec<DownloadItem>>>,
    controls: Arc<Mutex<HashMap<String, DownloadControl>>>,
    rt_handle: tokio::runtime::Handle,
    on_change: Arc<dyn Fn(Vec<DownloadItem>) + Send + Sync>,
}

impl DownloadManager {
    #[cfg(test)]
    pub fn new(
        rt_handle: tokio::runtime::Handle,
        on_change: Arc<dyn Fn(Vec<DownloadItem>) + Send + Sync>,
    ) -> Arc<Self> {
        Self::with_initial_history(rt_handle, Vec::new(), on_change)
    }

    pub fn with_initial_history(
        rt_handle: tokio::runtime::Handle,
        mut initial_items: Vec<DownloadItem>,
        on_change: Arc<dyn Fn(Vec<DownloadItem>) + Send + Sync>,
    ) -> Arc<Self> {
        let mut controls = HashMap::new();
        for it in &mut initial_items {
            if it.status == "downloading" {
                it.status = "paused".to_string();
                it.speed_bps = 0;
            }
            if it.status == "paused" || it.status == "error" || it.status == "blocked_risk" {
                controls.insert(
                    it.id.clone(),
                    DownloadControl {
                        paused: Arc::new(AtomicBool::new(true)),
                        canceled: Arc::new(AtomicBool::new(false)),
                        downloaded: Arc::new(AtomicU64::new(it.downloaded_bytes)),
                        threads: it.threads.clamp(1, 12),
                        url: it.url.clone(),
                        file_path: PathBuf::from(&it.file_path),
                        cookie_header: None,
                        referer: None,
                    },
                );
            }
        }
        Arc::new(Self {
            items: Arc::new(Mutex::new(initial_items)),
            controls: Arc::new(Mutex::new(controls)),
            rt_handle,
            on_change,
        })
    }

    pub fn list(&self) -> Vec<DownloadItem> {
        self.items.lock().clone()
    }

    pub fn start_download(
        self: &Arc<Self>,
        url: String,
        suggested_name: Option<String>,
        download_dir: String,
        threads: usize,
    ) -> String {
        self.start_download_with_auth(url, suggested_name, download_dir, threads, None, None)
    }

    pub fn start_download_with_auth(
        self: &Arc<Self>,
        url: String,
        suggested_name: Option<String>,
        download_dir: String,
        threads: usize,
        cookie_header: Option<String>,
        referer: Option<String>,
    ) -> String {
        let id = Uuid::new_v4().to_string();
        let filename = suggested_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| infer_filename(&url));
        let clean_name = sanitize_filename(&filename);
        let dir = PathBuf::from(&download_dir);
        let _ = std::fs::create_dir_all(&dir);
        let file_path = unique_file_path(&dir, &clean_name);
        let final_name = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let clamped_threads = threads.clamp(1, 12);

        let item = DownloadItem {
            id: id.clone(),
            url: url.clone(),
            filename: final_name,
            file_path: file_path.to_string_lossy().to_string(),
            total_bytes: 0,
            downloaded_bytes: 0,
            speed_bps: 0,
            threads: clamped_threads,
            status: "downloading".to_string(),
            error: None,
            risk_reason: None,
            created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
            supports_range: false,
        };

        self.items.lock().insert(0, item);

        let paused = Arc::new(AtomicBool::new(false));
        let canceled = Arc::new(AtomicBool::new(false));
        let downloaded = Arc::new(AtomicU64::new(0));

        self.controls.lock().insert(
            id.clone(),
            DownloadControl {
                paused: paused.clone(),
                canceled: canceled.clone(),
                downloaded: downloaded.clone(),
                threads: clamped_threads,
                url: url.clone(),
                file_path: file_path.clone(),
                cookie_header: cookie_header.clone(),
                referer: referer.clone(),
            },
        );

        self.emit();

        let mgr = self.clone();
        let id_clone = id.clone();
        self.rt_handle.spawn(async move {
            mgr.run_download_task(
                id_clone,
                url,
                file_path,
                clamped_threads,
                paused,
                canceled,
                downloaded,
                cookie_header,
                referer,
            )
            .await;
        });

        id
    }

    /// Registra um download sinalizado como potencialmente malicioso/arriscado no histórico SEM baixar nada ainda.
    /// O usuário pode descartar ou clicar em "Baixar mesmo assim" (`bypass_risk_and_start`).
    #[allow(clippy::too_many_arguments)]
    pub fn queue_risky_download(
        self: &Arc<Self>,
        url: String,
        suggested_name: Option<String>,
        download_dir: String,
        threads: usize,
        cookie_header: Option<String>,
        referer: Option<String>,
        risk_reason: String,
    ) -> String {
        let id = Uuid::new_v4().to_string();
        let filename = suggested_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| infer_filename(&url));
        let clean_name = sanitize_filename(&filename);
        let dir = PathBuf::from(&download_dir);
        let _ = std::fs::create_dir_all(&dir);
        let file_path = unique_file_path(&dir, &clean_name);
        let final_name = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let clamped_threads = threads.clamp(1, 12);

        let item = DownloadItem {
            id: id.clone(),
            url: url.clone(),
            filename: final_name,
            file_path: file_path.to_string_lossy().to_string(),
            total_bytes: 0,
            downloaded_bytes: 0,
            speed_bps: 0,
            threads: clamped_threads,
            status: "blocked_risk".to_string(),
            error: None,
            risk_reason: Some(risk_reason),
            created_at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
            supports_range: false,
        };

        self.items.lock().insert(0, item);
        self.controls.lock().insert(
            id.clone(),
            DownloadControl {
                paused: Arc::new(AtomicBool::new(true)),
                canceled: Arc::new(AtomicBool::new(false)),
                downloaded: Arc::new(AtomicU64::new(0)),
                threads: clamped_threads,
                url,
                file_path,
                cookie_header,
                referer,
            },
        );
        self.emit();
        id
    }

    /// Libera um download sinalizado ("Baixar mesmo assim") e inicia a transferência imediatamente.
    pub fn bypass_risk_and_start(self: &Arc<Self>, id: &str) -> bool {
        let info = {
            let mut controls = self.controls.lock();
            if let Some(ctrl) = controls.get_mut(id) {
                ctrl.paused.store(false, Ordering::SeqCst);
                ctrl.canceled.store(false, Ordering::SeqCst);
                Some((
                    ctrl.url.clone(),
                    ctrl.file_path.clone(),
                    ctrl.threads,
                    ctrl.paused.clone(),
                    ctrl.canceled.clone(),
                    ctrl.downloaded.clone(),
                    ctrl.cookie_header.clone(),
                    ctrl.referer.clone(),
                ))
            } else {
                None
            }
        };

        let Some((url, file_path, threads, paused, canceled, downloaded, cookie_header, referer)) =
            info
        else {
            return false;
        };

        let mut started = false;
        {
            let mut list = self.items.lock();
            if let Some(it) = list.iter_mut().find(|i| i.id == id) {
                if it.status == "blocked_risk" {
                    it.status = "downloading".to_string();
                    it.error = None;
                    started = true;
                }
            }
        }
        if !started {
            return false;
        }
        self.emit();

        let mgr = self.clone();
        let id_str = id.to_string();
        self.rt_handle.spawn(async move {
            mgr.run_download_task(
                id_str,
                url,
                file_path,
                threads,
                paused,
                canceled,
                downloaded,
                cookie_header,
                referer,
            )
            .await;
        });
        true
    }

    pub fn remove_item(&self, id: &str) {
        if let Some(ctrl) = self.controls.lock().remove(id) {
            ctrl.canceled.store(true, Ordering::SeqCst);
        }
        self.items.lock().retain(|i| i.id != id);
        self.emit();
    }

    pub fn pause(&self, id: &str) {
        if let Some(ctrl) = self.controls.lock().get(id) {
            ctrl.paused.store(true, Ordering::SeqCst);
        }
        if let Some(it) = self.items.lock().iter_mut().find(|i| i.id == id) {
            if it.status == "downloading" {
                it.status = "paused".to_string();
                it.speed_bps = 0;
            }
        }
        self.emit();
    }

    pub fn resume(self: &Arc<Self>, id: &str) {
        let info = {
            let mut controls = self.controls.lock();
            if let Some(ctrl) = controls.get_mut(id) {
                ctrl.paused.store(false, Ordering::SeqCst);
                ctrl.canceled.store(false, Ordering::SeqCst);
                Some((
                    ctrl.url.clone(),
                    ctrl.file_path.clone(),
                    ctrl.threads,
                    ctrl.paused.clone(),
                    ctrl.canceled.clone(),
                    ctrl.downloaded.clone(),
                    ctrl.cookie_header.clone(),
                    ctrl.referer.clone(),
                ))
            } else {
                None
            }
        };

        if let Some((url, file_path, threads, paused, canceled, downloaded, cookie_header, referer)) = info {
            let needs_restart = {
                let mut list = self.items.lock();
                if let Some(it) = list.iter_mut().find(|i| i.id == id) {
                    if it.status == "paused" || it.status == "error" {
                        it.status = "downloading".to_string();
                        it.error = None;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            self.emit();

            if needs_restart {
                downloaded.store(0, Ordering::SeqCst);
                let mgr = self.clone();
                let id_str = id.to_string();
                self.rt_handle.spawn(async move {
                    mgr.run_download_task(
                        id_str,
                        url,
                        file_path,
                        threads,
                        paused,
                        canceled,
                        downloaded,
                        cookie_header,
                        referer,
                    )
                    .await;
                });
            }
        }
    }

    pub fn cancel(&self, id: &str) {
        let path = {
            let controls = self.controls.lock();
            if let Some(ctrl) = controls.get(id) {
                ctrl.canceled.store(true, Ordering::SeqCst);
                Some(ctrl.file_path.clone())
            } else {
                None
            }
        };
        if let Some(it) = self.items.lock().iter_mut().find(|i| i.id == id) {
            it.status = "canceled".to_string();
            it.speed_bps = 0;
        }
        if let Some(p) = path {
            let _ = std::fs::remove_file(p);
        }
        self.emit();
    }

    pub fn clear_completed(&self) {
        self.items
            .lock()
            .retain(|i| i.status == "downloading" || i.status == "paused");
        self.emit();
    }

    pub fn open_file(&self, id: &str) {
        if let Some(it) = self.items.lock().iter().find(|i| i.id == id) {
            let path = Path::new(&it.file_path);
            if !path.is_file() {
                return;
            }
            // Usa Win32 ShellExecuteW nativo (sem cmd.exe — imune a command injection)
            let path_h = HSTRING::from(it.file_path.as_str());
            unsafe {
                let _ = ShellExecuteW(
                    HWND::default(),
                    w!("open"),
                    PCWSTR(path_h.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    SW_SHOWNORMAL,
                );
            }
        }
    }

    pub fn open_folder(&self, id: &str) {
        if let Some(it) = self.items.lock().iter().find(|i| i.id == id) {
            let arg = format!("/select,\"{}\"", it.file_path);
            let _ = std::process::Command::new("explorer")
                .arg(arg)
                .spawn();
        }
    }

    fn emit(&self) {
        (self.on_change)(self.items.lock().clone());
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_download_task(
        self: Arc<Self>,
        id: String,
        url: String,
        file_path: PathBuf,
        threads: usize,
        paused: Arc<AtomicBool>,
        canceled: Arc<AtomicBool>,
        downloaded: Arc<AtomicU64>,
        cookie_header: Option<String>,
        referer: Option<String>,
    ) {
        if let Err(err) = security::validate_download_url(&url) {
            self.mark_error(&id, err);
            return;
        }

        let mut default_headers = reqwest::header::HeaderMap::new();
        if let Some(ref cookie) = cookie_header {
            if !cookie.is_empty() {
                if let Ok(val) = reqwest::header::HeaderValue::from_str(cookie) {
                    default_headers.insert(reqwest::header::COOKIE, val);
                }
            }
        }
        if let Some(ref rf) = referer {
            if !rf.is_empty() {
                if let Ok(val) = reqwest::header::HeaderValue::from_str(rf) {
                    default_headers.insert(reqwest::header::REFERER, val);
                }
            }
        }

        let client = match reqwest::Client::builder()
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .default_headers(default_headers)
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Aegis/1.4")
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                self.mark_error(&id, format!("Cliente HTTP falhou: {e}"));
                return;
            }
        };

        // 1. Sonda HEAD para detectar tamanho total e suporte a Range (multi-conexão)
        let mut total_size: u64 = 0;
        let mut supports_range = false;

        if let Ok(head) = client.head(&url).send().await {
            if let Some(len) = head
                .headers()
                .get(reqwest::header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
            {
                total_size = len;
            }
            if let Some(ar) = head
                .headers()
                .get(reqwest::header::ACCEPT_RANGES)
                .and_then(|v| v.to_str().ok())
            {
                supports_range = ar.to_lowercase().contains("bytes");
            }
        }

        // Se o servidor suporta Range e o arquivo >= 512 KB, dispara download multi-conexão paralelo!
        let use_multi = supports_range && total_size >= 512 * 1024 && threads > 1;

        {
            let mut list = self.items.lock();
            if let Some(it) = list.iter_mut().find(|i| i.id == id) {
                it.total_bytes = total_size;
                it.supports_range = use_multi;
                it.threads = if use_multi { threads } else { 1 };
            }
        }
        self.emit();

        // Tarefa monitora de velocidade suavizada (janela deslizante de 3s + EMA) a cada 500ms
        let monitor_done = Arc::new(AtomicBool::new(false));
        {
            let items_m = self.items.clone();
            let dl_m = downloaded.clone();
            let done_m = monitor_done.clone();
            let cb_m = self.on_change.clone();
            let id_m = id.clone();
            tokio::spawn(async move {
                let mut window: VecDeque<(std::time::Instant, u64)> = VecDeque::new();
                window.push_back((std::time::Instant::now(), 0));
                let mut smoothed_bps: f64 = 0.0;

                while !done_m.load(Ordering::Relaxed) {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    if done_m.load(Ordering::Relaxed) {
                        break;
                    }
                    let now = std::time::Instant::now();
                    let cur = dl_m.load(Ordering::Relaxed);
                    window.push_back((now, cur));

                    // Mantém janela móvel de 3 segundos para eliminar picos falsos de buffer TCP
                    while window.len() > 2 {
                        if let Some((oldest_t, _)) = window.front() {
                            if now.duration_since(*oldest_t).as_secs_f64() > 3.0 {
                                window.pop_front();
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }

                    let window_bps = if let Some((oldest_t, oldest_b)) = window.front() {
                        let dt = now.duration_since(*oldest_t).as_secs_f64();
                        if dt >= 0.25 {
                            cur.saturating_sub(*oldest_b) as f64 / dt
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };

                    if smoothed_bps <= 0.0 {
                        smoothed_bps = window_bps;
                    } else {
                        smoothed_bps = smoothed_bps * 0.65 + window_bps * 0.35;
                    }

                    let snap = {
                        let mut list = items_m.lock();
                        if let Some(it) = list.iter_mut().find(|i| i.id == id_m) {
                            if it.status == "downloading" {
                                it.downloaded_bytes = cur;
                                it.speed_bps = smoothed_bps.round() as u64;
                            }
                        }
                        list.clone()
                    };
                    cb_m(snap);
                }
            });
        }

        let result = if use_multi {
            download_segmented(
                &client,
                &url,
                &file_path,
                total_size,
                threads,
                paused.clone(),
                canceled.clone(),
                downloaded.clone(),
            )
            .await
        } else {
            download_single(
                &client,
                &url,
                &file_path,
                &self.items,
                &id,
                paused.clone(),
                canceled.clone(),
                downloaded.clone(),
            )
            .await
        };

        monitor_done.store(true, Ordering::SeqCst);

        if canceled.load(Ordering::SeqCst) {
            return;
        }
        if paused.load(Ordering::SeqCst) {
            return;
        }

        match result {
            Ok(()) => {
                let final_bytes = downloaded.load(Ordering::Relaxed);
                let mut list = self.items.lock();
                if let Some(it) = list.iter_mut().find(|i| i.id == id) {
                    it.downloaded_bytes = if it.total_bytes > 0 {
                        it.total_bytes
                    } else {
                        final_bytes
                    };
                    it.total_bytes = it.downloaded_bytes;
                    it.speed_bps = 0;
                    it.status = "completed".to_string();
                }
                drop(list);
                self.emit();
            }
            Err(err) => {
                self.mark_error(&id, err);
            }
        }
    }

    fn mark_error(&self, id: &str, err: String) {
        if let Some(it) = self.items.lock().iter_mut().find(|i| i.id == id) {
            it.status = "error".to_string();
            it.speed_bps = 0;
            it.error = Some(err);
        }
        self.emit();
    }
}

#[allow(clippy::too_many_arguments)]
async fn download_segmented(
    client: &reqwest::Client,
    url: &str,
    file_path: &Path,
    total_size: u64,
    threads: usize,
    paused: Arc<AtomicBool>,
    canceled: Arc<AtomicBool>,
    downloaded: Arc<AtomicU64>,
) -> Result<(), String> {
    // Pré-aloca o arquivo no disco
    {
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(file_path)
            .map_err(|e| format!("Falha ao criar arquivo: {e}"))?;
        file.set_len(total_size)
            .map_err(|e| format!("Falha ao alocar espaço: {e}"))?;
    }

    let chunk_size = total_size / threads as u64;
    let mut handles = Vec::with_capacity(threads);

    for idx in 0..threads {
        let start = idx as u64 * chunk_size;
        let end = if idx == threads - 1 {
            total_size - 1
        } else {
            (idx as u64 + 1) * chunk_size - 1
        };

        let c = client.clone();
        let u = url.to_string();
        let p = file_path.to_path_buf();
        let paused_c = paused.clone();
        let canceled_c = canceled.clone();
        let dl_c = downloaded.clone();

        handles.push(tokio::spawn(async move {
            let range_header = format!("bytes={start}-{end}");
            let resp = c
                .get(&u)
                .header(reqwest::header::RANGE, range_header)
                .send()
                .await
                .map_err(|e| format!("Segmento {idx} falhou: {e}"))?;

            if !resp.status().is_success() {
                return Err(format!("HTTP {} no segmento {idx}", resp.status()));
            }

            let mut file = OpenOptions::new()
                .write(true)
                .open(&p)
                .map_err(|e| e.to_string())?;
            file.seek(SeekFrom::Start(start))
                .map_err(|e| e.to_string())?;
            let mut writer = BufWriter::with_capacity(256 * 1024, file);

            let mut stream = resp.bytes_stream();
            while let Some(chunk_res) = stream.next().await {
                if canceled_c.load(Ordering::Relaxed) || paused_c.load(Ordering::Relaxed) {
                    let _ = writer.flush();
                    return Ok(());
                }
                let bytes = chunk_res.map_err(|e| e.to_string())?;
                writer.write_all(&bytes).map_err(|e| e.to_string())?;
                dl_c.fetch_add(bytes.len() as u64, Ordering::Relaxed);
            }
            writer.flush().map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        }));
    }

    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e),
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn download_single(
    client: &reqwest::Client,
    url: &str,
    file_path: &Path,
    items: &Arc<Mutex<Vec<DownloadItem>>>,
    id: &str,
    paused: Arc<AtomicBool>,
    canceled: Arc<AtomicBool>,
    downloaded: Arc<AtomicU64>,
) -> Result<(), String> {
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Erro na conexão: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Servidor retornou HTTP {}", resp.status()));
    }

    if let Some(len) = resp.content_length() {
        if let Some(it) = items.lock().iter_mut().find(|i| i.id == id) {
            it.total_bytes = len;
        }
    }

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(file_path)
        .map_err(|e| format!("Falha ao abrir arquivo: {e}"))?;
    let mut writer = BufWriter::with_capacity(256 * 1024, file);

    let mut stream = resp.bytes_stream();
    while let Some(chunk_res) = stream.next().await {
        if canceled.load(Ordering::Relaxed) || paused.load(Ordering::Relaxed) {
            let _ = writer.flush();
            return Ok(());
        }
        let bytes = chunk_res.map_err(|e| e.to_string())?;
        writer.write_all(&bytes).map_err(|e| e.to_string())?;
        downloaded.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    }
    writer.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn infer_filename(url_str: &str) -> String {
    if let Ok(parsed) = url::Url::parse(url_str) {
        if let Some(segs) = parsed.path_segments() {
            if let Some(last) = segs.last() {
                if !last.is_empty() && last.contains('.') {
                    return last.to_string();
                }
            }
        }
    }
    format!("download_{}.bin", Local::now().format("%H%M%S"))
}

fn sanitize_filename(name: &str) -> String {
    let base = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("arquivo_aegis.bin");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').to_string();
    if trimmed.is_empty() || trimmed == ".." {
        "arquivo_aegis.bin".to_string()
    } else if security::is_windows_reserved_filename(&trimmed) {
        format!("_{trimmed}")
    } else {
        trimmed.chars().take(180).collect()
    }
}

fn unique_file_path(dir: &Path, filename: &str) -> PathBuf {
    let base = dir.join(filename);
    if !base.exists() {
        return base;
    }
    let stem = Path::new(filename)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let ext = Path::new(filename)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    for i in 1..1000 {
        let candidate = dir.join(format!("{stem} ({i}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem}_{}{ext}", Local::now().timestamp()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_and_resume_download_from_non_tokio_thread_does_not_panic() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let mgr = DownloadManager::new(rt.handle().clone(), Arc::new(|_| {}));
        let tmp = std::env::temp_dir().join("aegis_dl_test");
        let id = mgr.start_download(
            "http://127.0.0.1:9/test.bin".to_string(),
            Some("test.bin".to_string()),
            tmp.to_string_lossy().to_string(),
            4,
        );
        mgr.pause(&id);
        mgr.resume(&id);
        mgr.cancel(&id);
        assert_eq!(mgr.list().len(), 1);
    }

    #[test]
    fn risky_download_stays_blocked_until_user_bypasses() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let mgr = DownloadManager::new(rt.handle().clone(), Arc::new(|_| {}));
        let id = mgr.queue_risky_download(
            "https://example.com/setup.exe".to_string(),
            Some("setup.exe".to_string()),
            std::env::temp_dir().to_string_lossy().to_string(),
            4,
            None,
            None,
            "Arquivo executável".to_string(),
        );
        let list = mgr.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].status, "blocked_risk");
        assert!(list[0].risk_reason.is_some());
        assert!(mgr.bypass_risk_and_start(&id));
        mgr.remove_item(&id);
        assert!(mgr.list().is_empty());
    }
}
