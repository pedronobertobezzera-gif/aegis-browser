use chrono::Local;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;

use crate::protocol::UpdateStatus;
use crate::security;

#[derive(Debug, Deserialize)]
struct SimpleManifest {
    version: Option<String>,
    tag_name: Option<String>,
    download_url: Option<String>,
    sha256: Option<String>,
    notes: Option<String>,
    body: Option<String>,
    assets: Option<Vec<GitHubAsset>>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct SponsorBlockEntry {
    segment: [f64; 2],
}

/// Compara duas versões semver simples (ex: "1.4.0" vs "1.5.0").
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let clean = s.trim().trim_start_matches('v').trim_start_matches('V');
        let mut parts = clean.split('.').map(|p| {
            p.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .unwrap_or(0)
        });
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(candidate) > parse(current)
}

/// Verifica atualizações de forma leve (1 único GET sob demanda ou na abertura).
/// Aceita tanto um JSON simples (`{"version":"1.5.0","download_url":"...","notes":"..."}`)
/// quanto a URL da API do GitHub Releases (`https://api.github.com/repos/USER/REPO/releases/latest`).
pub async fn check_for_updates(manifest_url: &str) -> UpdateStatus {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let now = Local::now().format("%d/%m/%Y %H:%M").to_string();
    let trimmed = manifest_url.trim();

    if trimmed.is_empty() {
        return UpdateStatus {
            current_version: current,
            latest_version: None,
            update_available: false,
            download_url: None,
            notes: None,
            checking: false,
            downloading: false,
            last_checked: Some(now),
            error: Some(
                "Configure a URL de atualizações (GitHub Releases ou JSON) para habilitar checagem remota."
                    .to_string(),
            ),
        };
    }

    if let Err(reason) = security::validate_https_remote_url(trimmed) {
        return UpdateStatus {
            current_version: current,
            last_checked: Some(now),
            error: Some(reason),
            ..Default::default()
        };
    }

    let client = match reqwest::Client::builder()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(10))
        .user_agent(format!("AegisBrowser/{current}"))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return UpdateStatus {
                current_version: current,
                last_checked: Some(now),
                error: Some(format!("Erro HTTP: {e}")),
                ..Default::default()
            };
        }
    };

    match client.get(trimmed).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<SimpleManifest>().await {
            Ok(m) => {
                let latest = m
                    .version
                    .or(m.tag_name)
                    .map(|v| v.trim_start_matches(['v', 'V']).to_string());
                let dl = m.download_url.or_else(|| {
                    m.assets.and_then(|list| {
                        list.iter()
                            .find(|a| {
                                let low = a.name.to_lowercase();
                                low.ends_with(".exe") || low.ends_with(".zip")
                            })
                            .map(|a| a.browser_download_url.clone())
                    })
                });
                // Exige HTTPS e bloqueia SSRF também na URL de download retornada pelo manifesto
                let safe_dl = dl.filter(|u| security::validate_https_remote_url(u).is_ok());
                let notes = m.notes.or(m.body);
                let _expected_hash = m.sha256;
                let avail = latest
                    .as_deref()
                    .map(|v| is_newer_version(&current, v))
                    .unwrap_or(false)
                    && safe_dl.is_some();
                UpdateStatus {
                    current_version: current,
                    latest_version: latest,
                    update_available: avail,
                    download_url: safe_dl,
                    notes,
                    checking: false,
                    downloading: false,
                    last_checked: Some(now),
                    error: None,
                }
            }
            Err(_) => UpdateStatus {
                current_version: current,
                last_checked: Some(now),
                error: Some("Formato de manifesto de atualização inválido.".to_string()),
                ..Default::default()
            },
        },
        Ok(resp) => UpdateStatus {
            current_version: current,
            last_checked: Some(now),
            error: Some(format!("Servidor retornou HTTP {}", resp.status().as_u16())),
            ..Default::default()
        },
        Err(_) => UpdateStatus {
            current_version: current,
            last_checked: Some(now),
            error: Some("Sem conexão com o servidor de atualizações.".to_string()),
            ..Default::default()
        },
    }
}

/// Baixa o novo executável (.exe) ou pacote (.zip), valida HTTPS, integridade de cabeçalho (PE/ZIP)
/// e agenda substituição segura com escape rígido contra command injection.
pub async fn download_and_stage_update(
    download_url: &str,
    expected_sha256: Option<&str>,
) -> Result<String, String> {
    security::validate_https_remote_url(download_url)?;

    let client = reqwest::Client::builder()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(120))
        .user_agent(format!("AegisBrowser/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Falha ao preparar cliente HTTP: {e}"))?;

    let resp = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Falha ao baixar atualização: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download falhou (HTTP {})", resp.status().as_u16()));
    }
    if let Some(len) = resp.content_length() {
        if len > 60 * 1024 * 1024 {
            return Err("Pacote de atualização excede o limite de segurança (60 MB).".to_string());
        }
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Erro ao ler atualização: {e}"))?;
    if bytes.len() < 100_000 || bytes.len() > 60 * 1024 * 1024 {
        return Err("Tamanho do arquivo de atualização fora do intervalo seguro.".to_string());
    }

    if let Some(expected) = expected_sha256 {
        let actual = security::sha256_bytes(&bytes)?;
        if !actual.eq_ignore_ascii_case(expected.trim()) {
            return Err("Falha na verificação de integridade SHA-256 da atualização.".to_string());
        }
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Não foi possível localizar o executável atual: {e}"))?;
    let temp_dir = std::env::temp_dir().join("AegisUpdate");
    let _ = std::fs::create_dir_all(&temp_dir);

    let is_zip = download_url.to_lowercase().contains(".zip");
    let staged_exe: PathBuf = if is_zip {
        if !security::has_valid_zip_header(&bytes) {
            return Err("Arquivo ZIP de atualização inválido ou adulterado.".to_string());
        }
        let zip_path = temp_dir.join("update.zip");
        std::fs::write(&zip_path, &bytes).map_err(|e| format!("Erro ao salvar ZIP: {e}"))?;
        let extract_dir = temp_dir.join("extracted");
        let _ = std::fs::remove_dir_all(&extract_dir);
        let zip_esc = security::escape_powershell_single_quoted(&zip_path.display().to_string());
        let ext_esc = security::escape_powershell_single_quoted(&extract_dir.display().to_string());
        let status = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!("Expand-Archive -Path '{zip_esc}' -DestinationPath '{ext_esc}' -Force"),
            ])
            .status()
            .map_err(|e| format!("Falha ao extrair atualização: {e}"))?;
        if !status.success() {
            return Err("Falha ao extrair pacote ZIP de atualização.".to_string());
        }
        let candidate = extract_dir.join("aegis-browser.exe");
        let exe_bytes = std::fs::read(&candidate)
            .map_err(|_| "aegis-browser.exe não encontrado dentro do pacote.".to_string())?;
        if !security::has_valid_pe_header(&exe_bytes) {
            return Err("Executável dentro do pacote não possui cabeçalho PE válido.".to_string());
        }
        candidate
    } else {
        if !security::has_valid_pe_header(&bytes) {
            return Err("Arquivo baixado não é um executável Windows válido.".to_string());
        }
        let exe_path = temp_dir.join("aegis-browser-new.exe");
        std::fs::write(&exe_path, &bytes).map_err(|e| format!("Erro ao salvar executável: {e}"))?;
        exe_path
    };

    // Cria script leve com escape rígido contra command injection
    let pid = std::process::id();
    let script_path = temp_dir.join("apply_update.ps1");
    let staged_esc = security::escape_powershell_single_quoted(&staged_exe.display().to_string());
    let cur_esc = security::escape_powershell_single_quoted(&current_exe.display().to_string());
    let script = format!(
        "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 400; Copy-Item -Path '{staged_esc}' -Destination '{cur_esc}' -Force; Start-Process -FilePath '{cur_esc}'"
    );
    std::fs::write(&script_path, script).map_err(|e| format!("Erro ao criar script de atualização: {e}"))?;

    let _ = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &script_path.to_string_lossy(),
        ])
        .spawn()
        .map_err(|e| format!("Erro ao iniciar aplicador de atualização: {e}"))?;

    Ok("Atualização pronta! Feche o Aegis para aplicar e reabrir automaticamente.".to_string())
}

/// Busca trechos de patrocínio/jabá na API pública do SponsorBlock (somente para vídeos do YouTube).
pub async fn fetch_sponsorblock_segments(video_id: &str) -> Vec<(f64, f64)> {
    let client = match reqwest::Client::builder()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(5))
        .user_agent("AegisBrowser/1.4")
        .build()
    {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    let url = format!(
        "https://sponsor.ajay.app/api/skipSegments?videoID={video_id}&categories=[\"sponsor\",\"selfpromo\",\"interaction\"]"
    );

    let Ok(resp) = client.get(&url).send().await else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(entries) = resp.json::<Vec<SponsorBlockEntry>>().await else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|e| e.segment[1] > e.segment[0] + 0.5)
        .map(|e| (e.segment[0], e.segment[1]))
        .collect()
}

/// Traduz lotes de textos da página sob demanda via endpoint público do Google Tradutor (sem CORS, zero custo idle).
pub async fn translate_batch_texts(
    items: Vec<(usize, String)>,
    target_lang: &str,
) -> Result<Vec<(usize, String)>, String> {
    if items.is_empty() {
        return Ok(Vec::new());
    }

    let client = reqwest::Client::builder()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(12))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("Falha HTTP: {e}"))?;

    let tl = if target_lang.trim().is_empty() {
        "pt"
    } else {
        target_lang.trim()
    };

    // Agrupa textos em lotes de até ~2800 caracteres usando marcador único para minimizar requisições HTTP
    let mut results = Vec::with_capacity(items.len());
    let mut chunk_ids: Vec<usize> = Vec::new();
    let mut chunk_texts: Vec<String> = Vec::new();
    let mut chunk_len: usize = 0;

    async fn flush_chunk(
        client: &reqwest::Client,
        tl: &str,
        ids: &[usize],
        texts: &[String],
        out: &mut Vec<(usize, String)>,
    ) -> Result<(), String> {
        if ids.is_empty() {
            return Ok(());
        }
        // Usa quebras de linha com separador numérico único que o tradutor preserva
        let joined = texts.join("\n[[AEGIS_SEP]]\n");
        let resp = client
            .get("https://translate.googleapis.com/translate_a/single")
            .query(&[
                ("client", "gtx"),
                ("sl", "auto"),
                ("tl", tl),
                ("dt", "t"),
                ("q", joined.as_str()),
            ])
            .send()
            .await
            .map_err(|_| "Sem conexão para traduzir a página.".to_string())?;

        if !resp.status().is_success() {
            return Err(format!("Serviço de tradução retornou HTTP {}", resp.status().as_u16()));
        }

        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|_| "Resposta inesperada do serviço de tradução.".to_string())?;

        let mut full = String::new();
        if let Some(arr) = json.get(0).and_then(|v| v.as_array()) {
            for seg in arr {
                if let Some(part) = seg.get(0).and_then(|v| v.as_str()) {
                    full.push_str(part);
                }
            }
        }

        let parts: Vec<&str> = full.split("[[AEGIS_SEP]]").collect();
        if parts.len() == ids.len() {
            for (id, translated) in ids.iter().zip(parts.iter()) {
                out.push((*id, translated.trim().to_string()));
            }
        } else {
            // Fallback por linhas quando o separador sofre alteração de espaço
            let alt: Vec<&str> = full.split("AEGIS_SEP").collect();
            for (i, id) in ids.iter().enumerate() {
                if let Some(t) = alt.get(i) {
                    let clean = t.trim().trim_matches(['[', ']']).trim().to_string();
                    if !clean.is_empty() {
                        out.push((*id, clean));
                    }
                }
            }
        }
        Ok(())
    }

    for (id, txt) in items {
        let len = txt.len() + 18;
        if !chunk_ids.is_empty() && (chunk_len + len > 2600 || chunk_ids.len() >= 28) {
            flush_chunk(&client, tl, &chunk_ids, &chunk_texts, &mut results).await?;
            chunk_ids.clear();
            chunk_texts.clear();
            chunk_len = 0;
        }
        chunk_ids.push(id);
        chunk_texts.push(txt);
        chunk_len += len;
    }
    flush_chunk(&client, tl, &chunk_ids, &chunk_texts, &mut results).await?;
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_version("1.4.0", "1.4.1"));
        assert!(is_newer_version("1.4.0", "v1.5.0"));
        assert!(is_newer_version("1.4.0", "2.0.0"));
        assert!(!is_newer_version("1.4.0", "1.4.0"));
        assert!(!is_newer_version("1.4.0", "1.3.9"));
    }
}
