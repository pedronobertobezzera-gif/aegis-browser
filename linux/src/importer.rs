use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::adblock::extract_domain;
use crate::protocol::{BookmarkItem, HistoryItem, TopSiteItem};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedBrowser {
    pub id: String,
    pub name: String,
    pub profile_label: String,
    pub has_bookmarks: bool,
    pub has_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSummary {
    pub source_name: String,
    pub bookmarks_imported: usize,
    pub history_imported: usize,
    pub top_sites_imported: usize,
}

struct BrowserSource {
    id: String,
    name: String,
    profile_label: String,
    bookmarks_path: Option<PathBuf>,
    history_path: Option<PathBuf>,
    is_firefox: bool,
}

fn discover_sources() -> Vec<BrowserSource> {
    let mut sources = Vec::new();
    let home = dirs::home_dir().unwrap_or_default();
    let cfg = dirs::config_dir().unwrap_or_else(|| home.join(".config"));

    let chromium_candidates: &[(&str, &str, PathBuf)] = &[
        ("chrome", "Google Chrome", cfg.join("google-chrome/Default")),
        ("chromium", "Chromium", cfg.join("chromium/Default")),
        ("brave", "Brave", cfg.join("BraveSoftware/Brave-Browser/Default")),
        ("vivaldi", "Vivaldi", cfg.join("vivaldi/Default")),
        ("opera", "Opera", cfg.join("opera")),
        ("edge", "Microsoft Edge", cfg.join("microsoft-edge/Default")),
        ("chrome_flatpak", "Google Chrome (Flatpak)", home.join(".var/app/com.google.Chrome/config/google-chrome/Default")),
        ("brave_flatpak", "Brave (Flatpak)", home.join(".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser/Default")),
    ];

    for (id, name, dir) in chromium_candidates {
        if !dir.exists() {
            continue;
        }
        let bm = dir.join("Bookmarks");
        let hist = dir.join("History");
        let bm_opt = bm.exists().then_some(bm);
        let hist_opt = hist.exists().then_some(hist);
        if bm_opt.is_some() || hist_opt.is_some() {
            sources.push(BrowserSource {
                id: (*id).to_string(),
                name: (*name).to_string(),
                profile_label: "Default".to_string(),
                bookmarks_path: bm_opt,
                history_path: hist_opt,
                is_firefox: false,
            });
        }
    }

    // Mozilla Firefox, Flatpak Firefox e Zen Browser no Linux
    let gecko_roots: &[(&str, &str, PathBuf)] = &[
        ("firefox", "Mozilla Firefox", home.join(".mozilla/firefox")),
        ("firefox_flatpak", "Firefox (Flatpak)", home.join(".var/app/org.mozilla.firefox/.mozilla/firefox")),
        ("zen", "Zen Browser", home.join(".zen")),
    ];

    for (id, name, profiles_dir) in gecko_roots {
        if let Ok(entries) = fs::read_dir(profiles_dir) {
            let mut best_places: Option<(u64, PathBuf, String)> = None;
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                let places = p.join("places.sqlite");
                if let Ok(meta) = fs::metadata(&places) {
                    let pname = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    if best_places
                        .as_ref()
                        .map(|(sz, _, _)| meta.len() > *sz)
                        .unwrap_or(true)
                    {
                        best_places = Some((meta.len(), places, pname));
                    }
                }
            }
            if let Some((_, places_path, pname)) = best_places {
                sources.push(BrowserSource {
                    id: (*id).to_string(),
                    name: (*name).to_string(),
                    profile_label: pname,
                    bookmarks_path: None,
                    history_path: Some(places_path),
                    is_firefox: true,
                });
            }
        }
    }

    sources
}

pub fn detect_installed_browsers() -> Vec<DetectedBrowser> {
    discover_sources()
        .into_iter()
        .map(|s| DetectedBrowser {
            id: s.id,
            name: s.name,
            profile_label: s.profile_label,
            has_bookmarks: s.bookmarks_path.is_some(),
            has_history: s.history_path.is_some(),
        })
        .collect()
}

pub fn import_from_browser(
    browser_id: &str,
    import_bookmarks: bool,
    import_history: bool,
) -> Result<(String, Vec<BookmarkItem>, Vec<HistoryItem>, Vec<TopSiteItem>), String> {
    let source = discover_sources()
        .into_iter()
        .find(|s| s.id == browser_id)
        .ok_or_else(|| "Navegador selecionado não encontrado no sistema".to_string())?;

    let mut bookmarks = Vec::new();
    let mut history = Vec::new();
    let mut top_sites = Vec::new();

    if import_bookmarks {
        if let Some(ref bm_path) = source.bookmarks_path {
            if let Ok(raw) = fs::read_to_string(bm_path) {
                bookmarks = parse_chromium_bookmarks(&raw);
            }
        }
    }

    if import_history {
        if let Some(ref hist_path) = source.history_path {
            // Copia o banco SQLite para temp para funcionar mesmo com o outro navegador aberto
            let tmp = std::env::temp_dir().join(format!("aegis_import_{}.sqlite", Uuid::new_v4()));
            if fs::copy(hist_path, &tmp).is_ok() {
                if let Ok(bytes) = fs::read(&tmp) {
                    let extracted = extract_urls_from_sqlite(&bytes, source.is_firefox);
                    let now = Local::now();
                    let date_label = now.format("%d/%m/%Y %H:%M").to_string();
                    let ts = now.timestamp();

                    let mut seen_urls = HashSet::new();
                    let mut seen_domains = HashSet::new();

                    for (url, title, visits) in extracted {
                        if !seen_urls.insert(url.clone()) {
                            continue;
                        }
                        let clean_title = if title.trim().is_empty() {
                            extract_domain(&url)
                        } else {
                            title.trim().to_string()
                        };
                        if history.len() < 400 {
                            history.push(HistoryItem {
                                id: Uuid::new_v4().to_string(),
                                url: url.clone(),
                                title: clean_title.clone(),
                                visited_at: date_label.clone(),
                                timestamp: ts,
                            });
                        }
                        let domain = extract_domain(&url);
                        if !domain.is_empty()
                            && seen_domains.insert(domain.clone())
                            && top_sites.len() < 12
                        {
                            top_sites.push(TopSiteItem {
                                url,
                                title: shorten_title(&clean_title),
                                domain,
                                visits: visits.max(1),
                                pinned: false,
                            });
                        }
                    }
                }
                let _ = fs::remove_file(&tmp);
            }
        }
    }

    Ok((source.name, bookmarks, history, top_sites))
}

pub fn parse_chromium_bookmarks(raw_json: &str) -> Vec<BookmarkItem> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_json) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let now = Local::now().format("%d/%m/%Y %H:%M").to_string();

    if let Some(roots) = val.get("roots").and_then(|r| r.as_object()) {
        for key in ["bookmark_bar", "other", "synced"] {
            if let Some(node) = roots.get(key) {
                walk_chromium_node(node, &now, &mut seen, &mut out);
            }
        }
    }
    out
}

fn walk_chromium_node(
    node: &serde_json::Value,
    created_at: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<BookmarkItem>,
) {
    if out.len() >= 500 {
        return;
    }
    let kind = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if kind == "url" {
        if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
            if (url.starts_with("http://") || url.starts_with("https://"))
                && seen.insert(url.to_string())
            {
                let name = node
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                let title = if name.is_empty() {
                    extract_domain(url)
                } else {
                    name.to_string()
                };
                out.push(BookmarkItem {
                    url: url.to_string(),
                    title,
                    created_at: created_at.to_string(),
                });
            }
        }
    } else if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for child in children {
            walk_chromium_node(child, created_at, seen, out);
        }
    }
}

/// Parser de arquivo HTML de favoritos (formato padrão Netscape exportado por Chrome, Edge, Firefox, Brave, etc.)
pub fn parse_html_bookmarks(html: &str) -> Vec<BookmarkItem> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let now = Local::now().format("%d/%m/%Y %H:%M").to_string();

    let lower = html.to_lowercase();
    let mut cursor = 0usize;
    while let Some(rel_a) = lower[cursor..].find("<a ") {
        let a_start = cursor + rel_a;
        let Some(rel_gt) = html[a_start..].find('>') else {
            break;
        };
        let tag_end = a_start + rel_gt;
        let tag_str = &html[a_start..tag_end];
        let tag_lower = &lower[a_start..tag_end];

        if let Some(href_pos) = tag_lower.find("href=") {
            let after = &tag_str[href_pos + 5..];
            let quote = after.chars().next().unwrap_or('"');
            let url = if quote == '"' || quote == '\'' {
                after[1..].split(quote).next().unwrap_or("")
            } else {
                after.split_whitespace().next().unwrap_or("")
            };

            if (url.starts_with("http://") || url.starts_with("https://"))
                && seen.insert(url.to_string())
            {
                let close_pos = lower[tag_end + 1..]
                    .find("</a>")
                    .map(|p| tag_end + 1 + p)
                    .unwrap_or(tag_end + 1);
                let raw_title = html[tag_end + 1..close_pos].trim();
                let title = decode_basic_entities(raw_title);
                out.push(BookmarkItem {
                    url: url.to_string(),
                    title: if title.is_empty() {
                        extract_domain(url)
                    } else {
                        title
                    },
                    created_at: now.clone(),
                });
            }
        }

        cursor = tag_end + 1;
        if out.len() >= 500 {
            break;
        }
    }

    out
}

/// Leitor leve e puro de Table B-Tree Leaf Pages (0x0D) SQLite3.
/// Extrai registros `(url, title, visit_count)` das tabelas `urls` (Chromium) ou `moz_places` (Firefox)
/// sem depender de DLLs externas.
pub fn extract_urls_from_sqlite(data: &[u8], is_firefox: bool) -> Vec<(String, String, u64)> {
    if data.len() < 100 || !data.starts_with(b"SQLite format 3\0") {
        return Vec::new();
    }
    let raw_ps = u16::from_be_bytes([data[16], data[17]]) as usize;
    let page_size = if raw_ps == 1 { 65536 } else { raw_ps };
    if page_size < 512 || page_size > 65536 {
        return Vec::new();
    }

    let num_pages = data.len() / page_size;
    let mut results: Vec<(String, String, u64)> = Vec::new();

    for page_idx in 0..num_pages {
        let page_start = page_idx * page_size;
        let page = &data[page_start..page_start + page_size];
        let hdr_off = if page_idx == 0 { 100 } else { 0 };
        if hdr_off + 8 >= page.len() {
            continue;
        }
        // 0x0D = Table B-Tree Leaf Page
        if page[hdr_off] != 0x0D {
            continue;
        }
        let cell_count = u16::from_be_bytes([page[hdr_off + 3], page[hdr_off + 4]]) as usize;
        let ptr_array_start = hdr_off + 8;
        if ptr_array_start + cell_count * 2 > page.len() {
            continue;
        }

        for i in 0..cell_count {
            let cell_off = u16::from_be_bytes([
                page[ptr_array_start + i * 2],
                page[ptr_array_start + i * 2 + 1],
            ]) as usize;
            if cell_off >= page.len() {
                continue;
            }
            if let Some(cols) = parse_sqlite_leaf_cell(&page[cell_off..]) {
                if let Some((url, title, visits)) = match_history_row(&cols, is_firefox) {
                    results.push((url, title, visits));
                    if results.len() >= 1200 {
                        break;
                    }
                }
            }
        }
        if results.len() >= 1200 {
            break;
        }
    }

    // Ordena por número de visitas (mais relevantes primeiro)
    results.sort_by(|a, b| b.2.cmp(&a.2));
    results
}

#[derive(Debug)]
enum SqlVal {
    Null,
    Int(i64),
    Text(String),
    Other,
}

fn parse_sqlite_leaf_cell(cell: &[u8]) -> Option<Vec<SqlVal>> {
    let (payload_len, p1) = read_varint(cell)?;
    let (_, p2) = read_varint(&cell[p1..])?;
    let payload_start = p1 + p2;
    if payload_start >= cell.len() {
        return None;
    }
    let avail = (cell.len() - payload_start).min(payload_len as usize);
    let payload = &cell[payload_start..payload_start + avail];

    let (hdr_len, mut pos) = read_varint(payload)?;
    let hdr_len = hdr_len as usize;
    if hdr_len < pos || hdr_len > payload.len() {
        return None;
    }

    let mut serial_types = Vec::new();
    while pos < hdr_len && serial_types.len() < 12 {
        let (st, n) = read_varint(&payload[pos..hdr_len])?;
        serial_types.push(st);
        pos += n;
    }

    let mut body_pos = hdr_len;
    let mut values = Vec::with_capacity(serial_types.len());

    for st in serial_types {
        match st {
            0 => values.push(SqlVal::Null),
            1 => {
                if body_pos + 1 > payload.len() {
                    return None;
                }
                values.push(SqlVal::Int(payload[body_pos] as i8 as i64));
                body_pos += 1;
            }
            2 => {
                if body_pos + 2 > payload.len() {
                    return None;
                }
                let v = i16::from_be_bytes([payload[body_pos], payload[body_pos + 1]]) as i64;
                values.push(SqlVal::Int(v));
                body_pos += 2;
            }
            3 => {
                if body_pos + 3 > payload.len() {
                    return None;
                }
                let b0 = payload[body_pos] as i8 as i64;
                let v = (b0 << 16) | ((payload[body_pos + 1] as i64) << 8) | (payload[body_pos + 2] as i64);
                values.push(SqlVal::Int(v));
                body_pos += 3;
            }
            4 => {
                if body_pos + 4 > payload.len() {
                    return None;
                }
                let v = i32::from_be_bytes([
                    payload[body_pos],
                    payload[body_pos + 1],
                    payload[body_pos + 2],
                    payload[body_pos + 3],
                ]) as i64;
                values.push(SqlVal::Int(v));
                body_pos += 4;
            }
            5 => {
                if body_pos + 6 > payload.len() {
                    return None;
                }
                body_pos += 6;
                values.push(SqlVal::Other);
            }
            6 => {
                if body_pos + 8 > payload.len() {
                    return None;
                }
                let v = i64::from_be_bytes([
                    payload[body_pos],
                    payload[body_pos + 1],
                    payload[body_pos + 2],
                    payload[body_pos + 3],
                    payload[body_pos + 4],
                    payload[body_pos + 5],
                    payload[body_pos + 6],
                    payload[body_pos + 7],
                ]);
                values.push(SqlVal::Int(v));
                body_pos += 8;
            }
            7 => {
                if body_pos + 8 > payload.len() {
                    return None;
                }
                body_pos += 8;
                values.push(SqlVal::Other);
            }
            8 => values.push(SqlVal::Int(0)),
            9 => values.push(SqlVal::Int(1)),
            n if n >= 12 && n % 2 == 0 => {
                let len = ((n - 12) / 2) as usize;
                if body_pos + len > payload.len() {
                    return None;
                }
                body_pos += len;
                values.push(SqlVal::Other);
            }
            n if n >= 13 && n % 2 == 1 => {
                let len = ((n - 13) / 2) as usize;
                if body_pos + len > payload.len() {
                    return None;
                }
                let s = String::from_utf8_lossy(&payload[body_pos..body_pos + len]).to_string();
                body_pos += len;
                values.push(SqlVal::Text(s));
            }
            _ => return None,
        }
    }

    Some(values)
}

fn match_history_row(cols: &[SqlVal], is_firefox: bool) -> Option<(String, String, u64)> {
    if cols.len() < 4 {
        return None;
    }
    // Tanto Chromium `urls` quanto Firefox `moz_places` guardam `url` na coluna 1 e `title` na coluna 2
    let url = match &cols[1] {
        SqlVal::Text(s) if s.starts_with("http://") || s.starts_with("https://") => s.clone(),
        _ => return None,
    };
    if url.len() > 400 || url.contains("accounts.google.com") {
        return None;
    }
    let title = match &cols[2] {
        SqlVal::Text(s) => s.clone(),
        SqlVal::Null => String::new(),
        _ => return None,
    };

    let visit_idx = if is_firefox { 4 } else { 3 };
    let visits = match cols.get(visit_idx) {
        Some(SqlVal::Int(v)) if *v >= 1 && *v < 1_000_000 => *v as u64,
        _ => {
            if is_firefox {
                1
            } else {
                return None;
            }
        }
    };

    Some((url, title, visits))
}

fn read_varint(bytes: &[u8]) -> Option<(u64, usize)> {
    let mut val: u64 = 0;
    for (i, &b) in bytes.iter().take(9).enumerate() {
        if i == 8 {
            val = (val << 8) | (b as u64);
            return Some((val, 9));
        }
        val = (val << 7) | ((b & 0x7F) as u64);
        if (b & 0x80) == 0 {
            return Some((val, i + 1));
        }
    }
    None
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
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

#[allow(dead_code)]
fn _path_exists(p: &Path) -> bool {
    p.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chromium_bookmarks_json() {
        let sample = r#"{
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "children": [
                        { "type": "url", "name": "GitHub", "url": "https://github.com" },
                        { "type": "folder", "children": [
                            { "type": "url", "name": "YouTube", "url": "https://www.youtube.com" }
                        ]}
                    ]
                }
            }
        }"#;
        let list = parse_chromium_bookmarks(sample);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].title, "GitHub");
        assert_eq!(list[1].url, "https://www.youtube.com");
    }

    #[test]
    fn parses_netscape_html_bookmarks() {
        let html = r#"
            <DL><p>
              <DT><A HREF="https://rust-lang.org">Rust &amp; Cargo</A>
              <DT><A HREF="https://example.com/docs">Docs</A>
            </DL>
        "#;
        let list = parse_html_bookmarks(html);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].title, "Rust & Cargo");
        assert_eq!(list[1].url, "https://example.com/docs");
    }
}
