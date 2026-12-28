use std::collections::{HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::Local;
use parking_lot::Mutex;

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

/// Extensões executáveis ou de script que exigem alerta de segurança ao usuário no download (Linux + multiplataforma).
pub fn is_dangerous_download_ext(filename: &str) -> bool {
    let low = filename.trim().to_ascii_lowercase();
    const EXTS: &[&str] = &[
        ".sh", ".run", ".appimage", ".deb", ".rpm", ".bin", ".elf", ".desktop", ".py", ".pl",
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

/// Escapa uma string de forma segura para literais single-quoted em POSIX sh (`'` -> `'\''`).
#[allow(dead_code)]
pub fn escape_posix_single_quoted(s: &str) -> String {
    s.replace('\'', "'\\''")
}

/// Implementação pura em Rust do SHA-256 (FIPS 180-4) — zero dependências nativas ou OpenSSL.
pub fn sha256_raw(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(((data.len() + 9 + 63) / 64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// HMAC-SHA256 (RFC 2104) usado para autenticar senhas cifradas no Cofre Linux.
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let kh = sha256_raw(key);
        k_block[..32].copy_from_slice(&kh);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let inner_hash = sha256_raw(&inner);

    let mut outer = Vec::with_capacity(64 + 32);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha256_raw(&outer)
}

/// Calcula SHA-256 em hexadecimal (puro Rust, multiplataforma).
pub fn sha256_bytes(data: &[u8]) -> Result<String, String> {
    let digest = sha256_raw(data);
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

/// Calcula SHA-256 de um arquivo em disco (ex.: verificação de integridade do executável atual ou atualização).
#[allow(dead_code)]
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Erro ao ler arquivo para hash: {e}"))?;
    sha256_bytes(&bytes)
}

/// Valida cabeçalho ELF do Linux (`\x7fELF`) para impedir que arquivos corrompidos ou HTML sejam tratados como executável.
pub fn has_valid_elf_header(bytes: &[u8]) -> bool {
    bytes.len() >= 64 && bytes[0] == 0x7F && bytes[1] == b'E' && bytes[2] == b'L' && bytes[3] == b'F'
}

/// Valida assinatura de arquivo GZIP / `.tar.gz` (`\x1f\x8b`).
pub fn has_valid_gzip_header(bytes: &[u8]) -> bool {
    bytes.len() >= 20 && bytes[0] == 0x1F && bytes[1] == 0x8B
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
    fn computes_standard_sha256_pure_rust() {
        let h = sha256_bytes(b"aegis-browser").expect("sha256");
        assert_eq!(h.len(), 64);
        let abc = sha256_bytes(b"abc").expect("sha256 abc");
        assert_eq!(
            abc,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let mut fake_elf = vec![0u8; 64];
        fake_elf[0..4].copy_from_slice(&[0x7F, b'E', b'L', b'F']);
        assert!(has_valid_elf_header(&fake_elf));
        assert!(!has_valid_elf_header(b"<html>not elf</html>"));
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
