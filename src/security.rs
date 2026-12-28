use std::collections::{HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::Local;
use parking_lot::Mutex;
use windows::Win32::Security::Cryptography::{
    BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptHashData, BCryptOpenAlgorithmProvider, BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE,
    BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS, BCRYPT_SHA256_ALGORITHM,
};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl RiskLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            RiskLevel::Low => "LOW",
            RiskLevel::Medium => "MEDIUM",
            RiskLevel::High => "HIGH",
            RiskLevel::Critical => "CRITICAL",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub timestamp: String,
    pub risk: RiskLevel,
    pub category: String,
    pub detail: String,
}

/// Monitoramento de segurança ultraleve em memória (máx. 120 eventos) + log rotacionado (máx. 64 KB).
/// Nunca registra senhas, tokens, cookies ou dados pessoais.
pub struct SecurityMonitor {
    events: Mutex<VecDeque<SecurityEvent>>,
    rate_buckets: Mutex<HashMap<String, VecDeque<Instant>>>,
    log_path: PathBuf,
}

impl SecurityMonitor {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            events: Mutex::new(VecDeque::with_capacity(128)),
            rate_buckets: Mutex::new(HashMap::new()),
            log_path: data_dir.join("security_events.log"),
        }
    }

    /// Registra um evento de segurança sanitizado (sem dados sensíveis) com rotação automática em 64 KB.
    pub fn record(&self, risk: RiskLevel, category: &str, detail: &str) {
        let clean_detail: String = detail
            .chars()
            .filter(|c| !c.is_control())
            .take(180)
            .collect();
        let ev = SecurityEvent {
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            risk,
            category: category.to_string(),
            detail: clean_detail,
        };

        let line = format!(
            "[{}] [{}] [{}] {}\n",
            ev.timestamp,
            ev.risk.as_str(),
            ev.category,
            ev.detail
        );

        {
            let mut q = self.events.lock();
            if q.len() >= 120 {
                q.pop_front();
            }
            q.push_back(ev);
        }

        // Rotação simples para nunca crescer em disco (limite 64 KB)
        if let Ok(meta) = std::fs::metadata(&self.log_path) {
            if meta.len() > 64 * 1024 {
                let _ = std::fs::write(&self.log_path, "");
            }
        }
        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
        {
            let _ = f.write_all(line.as_bytes());
        }
    }

    /// Rate limiter O(1) em janela deslizante para prevenir abuso de IPC, tradução, downloads e updates.
    pub fn allow_rate(&self, key: &str, max_events: usize, window: Duration) -> bool {
        let now = Instant::now();
        let mut map = self.rate_buckets.lock();
        if map.len() > 256 {
            map.retain(|_, q| {
                while let Some(&front) = q.front() {
                    if now.duration_since(front) > Duration::from_secs(120) {
                        q.pop_front();
                    } else {
                        break;
                    }
                }
                !q.is_empty()
            });
        }
        let q = map.entry(key.to_string()).or_default();
        while let Some(&front) = q.front() {
            if now.duration_since(front) > window {
                q.pop_front();
            } else {
                break;
            }
        }
        if q.len() >= max_events {
            return false;
        }
        q.push_back(now);
        true
    }
}

/// Bloqueia esquemas perigosos usados em ataques de injeção/execução no Windows e WebView2.
pub fn is_dangerous_scheme(raw: &str) -> bool {
    let low = raw.trim().to_ascii_lowercase();
    const BLOCKED: &[&str] = &[
        "javascript:",
        "vbscript:",
        "ms-msdt:",
        "search-ms:",
        "ms-officecmd:",
        "shell:",
        "cmd:",
        "powershell:",
        "mhtml:",
        "jscript:",
        "livescript:",
        "filesystem:",
    ];
    BLOCKED.iter().any(|p| low.starts_with(p))
}

/// Valida URLs de navegação vindas de abas web ou comandos IPC.
/// Permite apenas `http://`, `https://`, `aegis://`, `about:blank` e `file://` apenas se explícito.
pub fn is_safe_web_url(raw: &str, allow_file: bool) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 8192 || is_dangerous_scheme(trimmed) {
        return false;
    }
    if trimmed == "about:blank" || trimmed.starts_with("aegis://") {
        return true;
    }
    let Ok(parsed) = url::Url::parse(trimmed) else {
        return false;
    };
    match parsed.scheme() {
        "http" | "https" => parsed.host_str().is_some(),
        "file" => allow_file,
        _ => false,
    }
}

/// Detecta endereços privados, loopback ou link-local (proteção anti-SSRF em atualizações e downloads internos).
pub fn is_private_or_loopback_host(host: &str) -> bool {
    let h = host.trim().trim_matches(['[', ']']).to_ascii_lowercase();
    if h.is_empty()
        || h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
        || h == "metadata.google.internal"
    {
        return true;
    }
    if let Ok(ip) = h.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => {
                let oct = v4.octets();
                v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.is_broadcast()
                    || v4.is_multicast()
                    // CGNAT 100.64.0.0/10
                    || (oct[0] == 100 && (oct[1] & 0b1100_0000) == 64)
            }
            IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || ((v6.segments()[0] & 0xfe00) == 0xfc00) // ULA fc00::/7
                    || ((v6.segments()[0] & 0xffc0) == 0xfe80) // link-local fe80::/10
            }
        };
    }
    false
}

/// Valida URLs críticas (atualizações automáticas): exige HTTPS obrigatório e bloqueia destinos privados/SSRF.
pub fn validate_https_remote_url(raw: &str) -> Result<url::Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err("URL inválida ou vazia.".to_string());
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| "URL malformada.".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Conexões de atualização exigem HTTPS obrigatório.".to_string());
    }
    let Some(host) = parsed.host_str() else {
        return Err("Host ausente na URL.".to_string());
    };
    if is_private_or_loopback_host(host) {
        return Err("Host privado ou local bloqueado por proteção anti-SSRF.".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("Credenciais embutidas na URL não são permitidas.".to_string());
    }
    Ok(parsed)
}

/// Valida URLs de download HTTP/HTTPS bloqueando esquemas perigosos e endpoints de metadados cloud (169.254.169.254).
pub fn validate_download_url(raw: &str) -> Result<url::Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 4096 || is_dangerous_scheme(trimmed) {
        return Err("URL de download bloqueada por segurança.".to_string());
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| "URL de download inválida.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Apenas downloads HTTP/HTTPS são permitidos.".to_string());
    }
    let Some(host) = parsed.host_str() else {
        return Err("Host inválido na URL de download.".to_string());
    };
    let h = host.trim().trim_matches(['[', ']']).to_ascii_lowercase();
    if h == "169.254.169.254" || h == "metadata.google.internal" {
        return Err("Destino de metadados bloqueado por proteção anti-SSRF.".to_string());
    }
    Ok(parsed)
}

/// Extensões executáveis ou de script que exigem alerta de segurança ao usuário no download.
pub fn is_dangerous_download_ext(filename: &str) -> bool {
    let low = filename.trim().to_ascii_lowercase();
    const EXTS: &[&str] = &[
        ".exe", ".msi", ".bat", ".cmd", ".ps1", ".vbs", ".vbe", ".js", ".jse", ".scr", ".hta",
        ".com", ".pif", ".lnk", ".reg", ".jar", ".dll", ".cpl", ".wsf",
    ];
    EXTS.iter().any(|e| low.ends_with(e))
}

/// Bloqueia nomes reservados de dispositivo no Windows (CON, PRN, AUX, NUL, COM1-9, LPT1-9).
pub fn is_windows_reserved_filename(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Escapa uma string de forma segura para uso em literais single-quoted do PowerShell (`'` -> `''`).
pub fn escape_powershell_single_quoted(s: &str) -> String {
    s.replace('\'', "''")
}

/// Calcula SHA-256 usando Windows CNG nativo (`bcrypt.dll`) — 0 crates extras, alta performance em C nativo.
pub fn sha256_bytes(data: &[u8]) -> Result<String, String> {
    unsafe {
        let mut alg = BCRYPT_ALG_HANDLE::default();
        BCryptOpenAlgorithmProvider(
            &mut alg,
            BCRYPT_SHA256_ALGORITHM,
            None,
            BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
        )
        .ok()
        .map_err(|_| "Falha ao abrir provedor SHA-256 CNG".to_string())?;

        let mut hash = BCRYPT_HASH_HANDLE::default();
        let create_res = BCryptCreateHash(alg, &mut hash, None, None, 0).ok();
        if create_res.is_err() {
            let _ = BCryptCloseAlgorithmProvider(alg, 0);
            return Err("Falha ao criar hash SHA-256".to_string());
        }

        let hash_res = BCryptHashData(hash, data, 0).ok();
        let mut digest = [0u8; 32];
        let finish_res = if hash_res.is_ok() {
            BCryptFinishHash(hash, &mut digest, 0).ok()
        } else {
            Err(windows::core::Error::from_win32())
        };

        let _ = BCryptDestroyHash(hash);
        let _ = BCryptCloseAlgorithmProvider(alg, 0);

        finish_res.map_err(|_| "Falha ao finalizar SHA-256".to_string())?;

        let mut hex = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write;
            let _ = write!(&mut hex, "{b:02x}");
        }
        Ok(hex)
    }
}

/// Calcula SHA-256 de um arquivo em disco (ex.: verificação de integridade do executável atual ou atualização).
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Erro ao ler arquivo para hash: {e}"))?;
    sha256_bytes(&bytes)
}

/// Valida cabeçalho PE do Windows (`MZ`) para impedir que arquivos corrompidos ou HTML sejam tratados como executável.
pub fn has_valid_pe_header(bytes: &[u8]) -> bool {
    bytes.len() >= 64 && bytes[0] == b'M' && bytes[1] == b'Z'
}

/// Valida assinatura de arquivo ZIP (`PK\x03\x04`).
pub fn has_valid_zip_header(bytes: &[u8]) -> bool {
    bytes.len() >= 30 && bytes[0] == b'P' && bytes[1] == b'K' && bytes[2] == 3 && bytes[3] == 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_dangerous_navigation_schemes() {
        assert!(is_dangerous_scheme("javascript:alert(1)"));
        assert!(is_dangerous_scheme("  JAVASCRIPT:void(0)"));
        assert!(is_dangerous_scheme("vbscript:msgbox(1)"));
        assert!(is_dangerous_scheme("ms-msdt:/id PCWDiagnostic"));
        assert!(is_dangerous_scheme("search-ms:query=test"));
        assert!(!is_dangerous_scheme("https://example.com"));
        assert!(!is_dangerous_scheme("aegis://settings"));
    }

    #[test]
    fn enforces_https_and_anti_ssrf_for_updates() {
        assert!(validate_https_remote_url("https://api.github.com/repos/user/aegis/releases/latest").is_ok());
        assert!(validate_https_remote_url("http://api.github.com/repos/user/aegis/releases/latest").is_err());
        assert!(validate_https_remote_url("https://127.0.0.1/update.json").is_err());
        assert!(validate_https_remote_url("https://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_https_remote_url("https://192.168.1.10/update.json").is_err());
        assert!(validate_https_remote_url("https://localhost:8080/update.json").is_err());
        assert!(validate_https_remote_url("https://user:pass@example.com/update.json").is_err());
    }

    #[test]
    fn detects_dangerous_downloads_and_reserved_names() {
        assert!(is_dangerous_download_ext("instalador.EXE"));
        assert!(is_dangerous_download_ext("script.ps1"));
        assert!(is_dangerous_download_ext("atalho.lnk"));
        assert!(!is_dangerous_download_ext("documento.pdf"));
        assert!(!is_dangerous_download_ext("foto.png"));
        assert!(is_windows_reserved_filename("CON.txt"));
        assert!(is_windows_reserved_filename("nul"));
        assert!(!is_windows_reserved_filename("console.txt"));
    }

    #[test]
    fn computes_standard_sha256_via_windows_cng() {
        let h = sha256_bytes(b"aegis-browser").expect("sha256");
        assert_eq!(h.len(), 64);
        // SHA-256 oficial de "abc"
        let abc = sha256_bytes(b"abc").expect("sha256 abc");
        assert_eq!(
            abc,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rate_limiter_blocks_burst_and_allows_normal_usage() {
        let mon = SecurityMonitor::new(Path::new("."));
        assert!(mon.allow_rate("ipc_test", 3, Duration::from_secs(10)));
        assert!(mon.allow_rate("ipc_test", 3, Duration::from_secs(10)));
        assert!(mon.allow_rate("ipc_test", 3, Duration::from_secs(10)));
        assert!(!mon.allow_rate("ipc_test", 3, Duration::from_secs(10)));
    }
}
