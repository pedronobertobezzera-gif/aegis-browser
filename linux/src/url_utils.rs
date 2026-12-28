use crate::security;

pub fn build_ui_html() -> String {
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

pub fn resolve_omnibox_input(raw: &str, engine: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "aegis://newtab".to_string();
    }
    if trimmed.starts_with("aegis://") {
        return trimmed.to_string();
    }
    if security::is_dangerous_scheme(trimmed) {
        return "aegis://newtab".to_string();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    let looks_like_host = !trimmed.contains(' ')
        && (trimmed.starts_with("localhost")
            || trimmed.starts_with("127.0.0.1")
            || (trimmed.contains('.') && !trimmed.starts_with('.') && !trimmed.ends_with('.')));
    if looks_like_host {
        let scheme = if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
            "http"
        } else {
            "https"
        };
        return format!("{scheme}://{trimmed}");
    }

    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    match engine {
        "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
        "brave" => format!("https://search.brave.com/search?q={encoded}"),
        _ => format!("https://www.google.com/search?q={encoded}"),
    }
}

pub fn strip_tracking_params(raw_url: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(raw_url) else {
        return raw_url.to_string();
    };
    if parsed.query().is_none() {
        return raw_url.to_string();
    }
    const TRACK_KEYS: &[&str] = &[
        "fbclid",
        "gclid",
        "dclid",
        "msclkid",
        "mc_cid",
        "mc_eid",
        "yclid",
        "igshid",
        "si",
        "ref_src",
        "ref_url",
        "_hsenc",
        "_hsmi",
        "mkt_tok",
        "vero_id",
        "spm",
    ];
    let mut kept: Vec<(String, String)> = Vec::new();
    let mut removed_any = false;
    for (k, v) in parsed.query_pairs() {
        let low = k.to_ascii_lowercase();
        if low.starts_with("utm_") || TRACK_KEYS.contains(&low.as_str()) {
            removed_any = true;
        } else {
            kept.push((k.into_owned(), v.into_owned()));
        }
    }
    if !removed_any {
        return raw_url.to_string();
    }
    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut ser = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in kept {
            ser.append_pair(&k, &v);
        }
        let q = ser.finish();
        parsed.set_query(Some(&q));
    }
    parsed.to_string()
}

/// Constrói o User-Agent nativo do Aegis Browser no Linux (identificado como Aegis/1.4.0,
/// mantendo compatibilidade com sites modernos sem marcas de outros navegadores).
pub fn linux_user_agent() -> String {
    format!(
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Aegis/{}",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_search_and_urls_correctly() {
        assert_eq!(
            resolve_omnibox_input("rust linux", "google"),
            "https://www.google.com/search?q=rust+linux"
        );
        assert_eq!(
            resolve_omnibox_input("rust linux", "duckduckgo"),
            "https://duckduckgo.com/?q=rust+linux"
        );
        assert_eq!(
            resolve_omnibox_input("youtube.com", "google"),
            "https://youtube.com"
        );
        assert_eq!(
            resolve_omnibox_input("aegis://settings", "google"),
            "aegis://settings"
        );
        assert_eq!(
            resolve_omnibox_input("javascript:alert(1)", "google"),
            "aegis://newtab"
        );
    }

    #[test]
    fn strips_tracking_query_params_cleanly() {
        assert_eq!(
            strip_tracking_params("https://example.com/post?id=42&utm_source=x&fbclid=abc"),
            "https://example.com/post?id=42"
        );
        assert_eq!(
            strip_tracking_params("https://example.com/?utm_medium=email"),
            "https://example.com/"
        );
    }

    #[test]
    fn builds_clean_linux_aegis_user_agent() {
        let ua = linux_user_agent();
        assert!(ua.contains("X11; Linux x86_64"));
        assert!(ua.contains("Aegis/"));
        assert!(!ua.contains("Edg/"));
        assert!(!ua.contains("Microsoft Edge"));
    }

    #[test]
    fn ui_html_embeds_all_assets_and_i18n() {
        let html = build_ui_html();
        assert!(!html.contains("/*__AEGIS_CSS__*/"));
        assert!(!html.contains("/*__AEGIS_I18N__*/"));
        assert!(!html.contains("/*__AEGIS_JS__*/"));
        assert!(!html.contains("__AEGIS_LOGO_URI__"));
        assert!(html.contains("__aegisI18n"));
        assert!(html.contains("window.__aegisReceive"));
    }
}
