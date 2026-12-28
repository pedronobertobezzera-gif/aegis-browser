use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use parking_lot::RwLock;

use crate::protocol::AdblockStats;

/// Lista base robusta de domínios de anúncios, rastreadores, telemetria e pop-ups.
/// O usuário também pode atualizar listas completas da comunidade com 1 clique.
const BUILTIN_AD_DOMAINS: &[&str] = &[
    // Google / YouTube Ads & Analytics
    "doubleclick.net",
    "ad.doubleclick.net",
    "googleadservices.com",
    "googlesyndication.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "adservice.google.com",
    "adservice.google.com.br",
    "google-analytics.com",
    "ssl.google-analytics.com",
    "www.google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "imasdk.googleapis.com",
    "fundingchoicesmessages.google.com",
    "ade.googlesyndication.com",
    "partner.googleadservices.com",
    "ads.youtube.com",
    "2mdn.net",
    // Meta / Social Trackers
    "pixel.facebook.com",
    "an.facebook.com",
    "ads.twitter.com",
    "static.ads-twitter.com",
    "analytics.twitter.com",
    "ads-api.twitter.com",
    "analytics.tiktok.com",
    "ads.tiktok.com",
    "business-api.tiktok.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "snap.licdn.com",
    "tr.snapchat.com",
    "sc-static.net",
    "ct.pinterest.com",
    "ads.reddit.com",
    "events.redditmedia.com",
    // Major Programmatic Ad Networks
    "adnxs.com",
    "ib.adnxs.com",
    "amazon-adsystem.com",
    "aax.amazon-adsystem.com",
    "criteo.com",
    "criteo.net",
    "static.criteo.net",
    "gum.criteo.com",
    "taboola.com",
    "cdn.taboola.com",
    "trc.taboola.com",
    "outbrain.com",
    "widgets.outbrain.com",
    "log.outbrainimg.com",
    "pubmatic.com",
    "ads.pubmatic.com",
    "rubiconproject.com",
    "fastlane.rubiconproject.com",
    "openx.net",
    "rtb.openx.net",
    "adsrvr.org",
    "match.adsrvr.org",
    "casalemedia.com",
    "as-sec.casalemedia.com",
    "indexww.com",
    "smartadserver.com",
    "teads.tv",
    "a.teads.tv",
    "media.net",
    "contextual.media.net",
    "bidswitch.net",
    "sharethrough.com",
    "triplelift.com",
    "yieldmo.com",
    "33across.com",
    "sovrn.com",
    "lijit.com",
    "gumgum.com",
    "kargo.com",
    "spotxchange.com",
    "springserve.com",
    "innovid.com",
    "adform.net",
    "adroll.com",
    "d.adroll.com",
    "turn.com",
    "mathtag.com",
    "rlcdn.com",
    "bluekai.com",
    "krxd.net",
    "exelator.com",
    "demdex.net",
    "omtrdc.net",
    "everesttech.net",
    "tapad.com",
    "lotame.com",
    "crwdcntrl.net",
    "agkn.com",
    "eyeota.net",
    "addthis.com",
    "sharethis.com",
    "zedo.com",
    "mgid.com",
    "servicer.mgid.com",
    "jsc.mgid.com",
    "revcontent.com",
    "trends.revcontent.com",
    "adblade.com",
    "nativo.com",
    "jadserve.postrelease.com",
    "connatix.com",
    "primis.tech",
    "anyclip.com",
    "vidazoo.com",
    "vidoomy.com",
    "ezoic.net",
    "mediavine.com",
    "scripts.mediavine.com",
    "adthrive.com",
    "cafemedia.com",
    "freestar.com",
    "snigelweb.com",
    "playwire.com",
    "nitropay.com",
    "buysellads.com",
    "srv.buysellads.com",
    "carbonads.com",
    "srv.carbonads.net",
    "flashtalking.com",
    "serving-sys.com",
    "sizmek.com",
    "celtra.com",
    "mraid.org",
    "inmobi.com",
    "applovin.com",
    "unityads.unity3d.com",
    "vungle.com",
    "ironsrc.com",
    "chartboost.com",
    "mopub.com",
    "fyber.com",
    // Pop-ups, Pop-unders, Malvertising
    "popads.net",
    "c1.popads.net",
    "popcash.net",
    "propellerads.com",
    "adcash.com",
    "exoclick.com",
    "syndication.exoclick.com",
    "juicyads.com",
    "trafficjunky.net",
    "trafficfactory.biz",
    "adsterra.com",
    "highperformanceformat.com",
    "topcreativeformat.com",
    "hilltopads.net",
    "clickadu.com",
    "pushame.com",
    "monetag.com",
    "onclickalgo.com",
    "onclickmax.com",
    "acscdn.com",
    "a-ads.com",
    "coinzilla.com",
    "bitmedia.io",
    "coinhive.com",
    "cryptoloot.pro",
    // Analytics, Telemetry, Heatmaps & Ad Verification
    "scorecardresearch.com",
    "sb.scorecardresearch.com",
    "quantserve.com",
    "pixel.quantserve.com",
    "hotjar.com",
    "static.hotjar.com",
    "vars.hotjar.com",
    "clarity.ms",
    "mixpanel.com",
    "api.mixpanel.com",
    "segment.io",
    "cdn.segment.com",
    "api.segment.io",
    "amplitude.com",
    "api2.amplitude.com",
    "fullstory.com",
    "rs.fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "luckyorange.com",
    "optimizely.com",
    "cdn.optimizely.com",
    "kissmetrics.com",
    "chartbeat.com",
    "static.chartbeat.com",
    "ping.chartbeat.net",
    "parsely.com",
    "cdn.parsely.com",
    "newrelic.com",
    "bam.nr-data.net",
    "js-agent.newrelic.com",
    "browser-intake-datadoghq.com",
    "moatads.com",
    "z.moatads.com",
    "doubleverify.com",
    "cdn.doubleverify.com",
    "adsafeprotected.com",
    "pixel.adsafeprotected.com",
    "iasds01.com",
    "confiant-integrations.net",
    "permutive.com",
    "piano.io",
    "tinypass.com",
    "cxense.com",
    "onesignal.com",
    "cdn.onesignal.com",
    "pushengage.com",
    "izooto.com",
    "gravitec.net",
    "branch.io",
    "app.link",
    "adjust.com",
    "appsflyer.com",
    "kochava.com",
    "singular.net",
    "braze.com",
    "clevertap.com",
    "intercom.io",
    "heapanalytics.com",
    "pendo.io",
    "walkme.com",
    "hubspot.com",
    "js.hs-analytics.net",
    "js.hsadspixel.net",
    "marketo.net",
    "munchkin.marketo.net",
    "pardot.com",
    "pi.pardot.com",
    "bat.bing.com",
    "c.bing.com",
    "clarity.microsoft.com",
    "ads.yahoo.com",
    "analytics.yahoo.com",
    "geo.yahoo.com",
    "udc.yahoo.com",
    "gemini.yahoo.com",
    // Brasil / LATAM Ad & Tracker Servers
    "tm.uol.com.br",
    "bn.uol.com.br",
    "me.jsuol.com.br",
    "ads.globo.com",
    "s3.glbimg.com/v1/AUTH_da787d4f4e8d46e3aa76d55207e71544",
    "tailtarget.com",
    "d.tailtarget.com",
    "t.tailtarget.com",
    "navegg.com",
    "tag.navdmp.com",
    "r7ads.r7.com",
    "afilio.com.br",
    "lomadee.com",
    "ad.zanox.com",
    "awin1.com",
    "rakutenmarketing.com",
    "rtmark.net",
    "denakop.com",
    "r4you.co",
    "admanager.com.br",
    "uol.com.br.ad",
];

const URL_AD_PATTERNS: &[&str] = &[
    "/pagead/",
    "/ads/js/",
    "/adserver/",
    "/adservice/",
    "/ad_iframe",
    "/adsense/",
    "/doubleclick",
    "/popunder",
    "/prebid",
    "/gpt/pubads",
    "/pubads_impl",
    "googlesyndication.com/pagead",
    "youtube.com/api/stats/ads",
    "youtube.com/pagead/",
    "youtube.com/ptracking",
    "youtube.com/get_midroll",
    "/ad-delivery/",
    "/adslot",
    "/sponsored_content/",
    "/tracking/pixel",
    "/beacon/track",
    "banner_ad",
    "ad_banner",
];

pub struct AdBlockEngine {
    enabled: AtomicBool,
    cosmetic_enabled: AtomicBool,
    total_blocked: AtomicU64,
    bytes_saved: AtomicU64,
    time_saved_ms: AtomicU64,
    domains: RwLock<HashSet<String>>,
    custom_domains: RwLock<HashSet<String>>,
    allowed_sites: RwLock<HashSet<String>>,
    tab_counts: RwLock<HashMap<String, u64>>,
    hosts_cache_path: PathBuf,
}

impl AdBlockEngine {
    pub fn new(
        data_dir: PathBuf,
        initial_total: u64,
        initial_bytes: u64,
        initial_time_ms: u64,
        allowed: Vec<String>,
        custom: Vec<String>,
        cosmetic: bool,
    ) -> Self {
        let mut domain_set = HashSet::with_capacity(4096);
        for d in BUILTIN_AD_DOMAINS {
            domain_set.insert(d.to_lowercase());
        }

        let hosts_cache_path = data_dir.join("adblock_hosts.txt");
        if let Ok(content) = fs::read_to_string(&hosts_cache_path) {
            for line in content.lines() {
                let d = line.trim().to_lowercase();
                if !d.is_empty() && !d.starts_with('#') {
                    domain_set.insert(d);
                }
            }
        }

        let mut custom_set = HashSet::new();
        for d in custom {
            let clean = normalize_domain(&d);
            if !clean.is_empty() {
                custom_set.insert(clean);
            }
        }

        let mut allowed_set = HashSet::new();
        for s in allowed {
            let clean = normalize_domain(&s);
            if !clean.is_empty() {
                allowed_set.insert(clean);
            }
        }

        Self {
            enabled: AtomicBool::new(true),
            cosmetic_enabled: AtomicBool::new(cosmetic),
            total_blocked: AtomicU64::new(initial_total),
            bytes_saved: AtomicU64::new(initial_bytes),
            time_saved_ms: AtomicU64::new(initial_time_ms),
            domains: RwLock::new(domain_set),
            custom_domains: RwLock::new(custom_set),
            allowed_sites: RwLock::new(allowed_set),
            tab_counts: RwLock::new(HashMap::new()),
            hosts_cache_path,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn set_cosmetic_enabled(&self, enabled: bool) {
        self.cosmetic_enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn is_site_allowed(&self, site_domain: &str) -> bool {
        let clean = normalize_domain(site_domain);
        if clean.is_empty() {
            return false;
        }
        let allowed = self.allowed_sites.read();
        if allowed.contains(&clean) {
            return true;
        }
        // Check parent domain
        let mut parts = clean.as_str();
        while let Some(idx) = parts.find('.') {
            parts = &parts[idx + 1..];
            if allowed.contains(parts) {
                return true;
            }
        }
        false
    }

    pub fn set_site_allowed(&self, domain: &str, allow: bool) {
        let clean = normalize_domain(domain);
        if clean.is_empty() {
            return;
        }
        let mut allowed = self.allowed_sites.write();
        if allow {
            allowed.insert(clean);
        } else {
            allowed.remove(&clean);
        }
    }

    pub fn add_custom_domain(&self, domain: &str) {
        let clean = normalize_domain(domain);
        if !clean.is_empty() {
            self.custom_domains.write().insert(clean);
        }
    }

    pub fn remove_custom_domain(&self, domain: &str) {
        let clean = normalize_domain(domain);
        self.custom_domains.write().remove(&clean);
    }

    pub fn allowed_sites_list(&self) -> Vec<String> {
        let mut list: Vec<String> = self.allowed_sites.read().iter().cloned().collect();
        list.sort();
        list
    }

    pub fn custom_domains_list(&self) -> Vec<String> {
        let mut list: Vec<String> = self.custom_domains.read().iter().cloned().collect();
        list.sort();
        list
    }

    pub fn should_block_host(&self, host: &str) -> bool {
        if !self.is_enabled() {
            return false;
        }
        let clean = normalize_domain(host);
        if clean.is_empty() || clean == "localhost" || clean == "127.0.0.1" {
            return false;
        }
        if self.is_site_allowed(&clean) {
            return false;
        }

        let domains = self.domains.read();
        let custom = self.custom_domains.read();

        if domains.contains(&clean) || custom.contains(&clean) {
            return true;
        }

        // Checa subdomínios (ex: ads.foo.doubleclick.net -> doubleclick.net)
        let mut current = clean.as_str();
        while let Some(idx) = current.find('.') {
            current = &current[idx + 1..];
            if !current.contains('.') {
                break;
            }
            if domains.contains(current) || custom.contains(current) {
                return true;
            }
        }
        false
    }

    pub fn should_block_url(&self, request_url: &str, page_domain: &str) -> bool {
        if !self.is_enabled() {
            return false;
        }
        if !page_domain.is_empty() && self.is_site_allowed(page_domain) {
            return false;
        }

        if let Ok(parsed) = url::Url::parse(request_url) {
            if let Some(host) = parsed.host_str() {
                if self.should_block_host(host) {
                    return true;
                }
            }
        }

        let lower = request_url.to_lowercase();
        for pat in URL_AD_PATTERNS {
            if lower.contains(pat) {
                return true;
            }
        }
        false
    }

    pub fn record_block(&self, tab_id: Option<&str>) {
        self.total_blocked.fetch_add(1, Ordering::Relaxed);
        self.bytes_saved.fetch_add(44_000, Ordering::Relaxed);
        self.time_saved_ms.fetch_add(48, Ordering::Relaxed);
        if let Some(id) = tab_id {
            let mut map = self.tab_counts.write();
            *map.entry(id.to_string()).or_insert(0) += 1;
        }
    }

    pub fn reset_tab_count(&self, tab_id: &str) {
        self.tab_counts.write().insert(tab_id.to_string(), 0);
    }

    pub fn remove_tab_count(&self, tab_id: &str) {
        self.tab_counts.write().remove(tab_id);
    }

    pub fn tab_blocked_count(&self, tab_id: &str) -> u64 {
        *self.tab_counts.read().get(tab_id).unwrap_or(&0)
    }

    pub fn stats(&self) -> AdblockStats {
        let rules_count = self.domains.read().len() + self.custom_domains.read().len() + URL_AD_PATTERNS.len();
        AdblockStats {
            total_blocked: self.total_blocked.load(Ordering::Relaxed),
            bytes_saved_est: self.bytes_saved.load(Ordering::Relaxed),
            time_saved_ms_est: self.time_saved_ms.load(Ordering::Relaxed),
            rules_count,
        }
    }

    /// Baixa listas públicas confiáveis (Peter Lowe + StevenBlack hosts) para elevar a dezenas de milhares de regras!
    pub async fn update_remote_lists(&self) -> Result<usize, String> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .user_agent("AegisBrowser/1.0")
            .build()
            .map_err(|e| e.to_string())?;

        let sources = [
            "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=plain&showintro=0&mimetype=plaintext",
            "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts",
        ];

        let mut new_domains = HashSet::new();
        for d in BUILTIN_AD_DOMAINS {
            new_domains.insert(d.to_lowercase());
        }

        let mut fetched_any = false;
        for src in sources {
            if let Ok(resp) = client.get(src).send().await {
                if resp.status().is_success() {
                    if let Ok(text) = resp.text().await {
                        fetched_any = true;
                        for line in text.lines() {
                            let l = line.trim();
                            if l.is_empty() || l.starts_with('#') {
                                continue;
                            }
                            let domain = if l.starts_with("0.0.0.0 ") || l.starts_with("127.0.0.1 ") {
                                l.split_whitespace().nth(1).unwrap_or("")
                            } else {
                                l.split_whitespace().next().unwrap_or("")
                            };
                            let clean = normalize_domain(domain);
                            if clean.contains('.')
                                && clean != "localhost"
                                && clean != "localhost.localdomain"
                                && clean != "0.0.0.0"
                                && clean.len() < 120
                            {
                                new_domains.insert(clean);
                            }
                        }
                    }
                }
            }
        }

        if !fetched_any {
            return Err("Não foi possível baixar listas externas (verifique sua conexão).".to_string());
        }

        // Salva cache local para inicialização instantânea na próxima vez
        let mut sorted: Vec<String> = new_domains.iter().cloned().collect();
        sorted.sort();
        if let Some(parent) = self.hosts_cache_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&self.hosts_cache_path, sorted.join("\n"));

        let count = new_domains.len();
        *self.domains.write() = new_domains;
        Ok(count)
    }

    /// Script único e leve por aba: filtro cosmético, anti-cookie banner, Peek (Shift+Clique) e detecção de login.
    /// Usa um nonce criptográfico exclusivo da aba dentro da closure privada (invisível no escopo global `window`)
    /// para impedir que páginas web maliciosas forjem mensagens IPC para o núcleo Rust.
    pub fn document_init_script(cosmetic: bool, block_cookies: bool, ipc_nonce: &str) -> String {
        let mut css = String::new();
        if cosmetic {
            css.push_str(
                r#"
    ins.adsbygoogle,
    .adsbygoogle,
    [id^="google_ads_iframe"],
    [id^="div-gpt-ad"],
    [data-ad-slot],
    [data-ad-client],
    .OUTBRAIN,
    .ob-widget,
    .taboola-container,
    #taboola-below-article-thumbnails,
    #taboola-right-rail-thumbnails,
    .trc_rbox_container,
    .mgbox,
    .ad-container,
    .ad-banner,
    .ad-wrapper,
    .sponsored-post,
    ytd-display-ad-renderer,
    ytd-promoted-sparkles-web-renderer,
    ytd-ad-slot-renderer,
    ytd-in-feed-ad-layout-renderer,
    ytd-banner-promo-renderer,
    #masthead-ad,
    .ytp-ad-overlay-container,
    .ytp-ad-text-overlay {
      display: none !important;
      visibility: hidden !important;
      height: 0 !important;
      min-height: 0 !important;
      pointer-events: none !important;
    }
"#,
            );
        }
        if block_cookies {
            css.push_str(
                r#"
    #onetrust-banner-sdk,
    #onetrust-consent-sdk,
    .onetrust-pc-dark-filter,
    #CybotCookiebotDialog,
    #CybotCookiebotDialogBodyUnderlay,
    .qc-cmp2-container,
    .fc-consent-root,
    .didomi-popup-container,
    #didomi-host,
    .truste_overlay,
    .truste_box_overlay,
    [id*="cookie-banner" i],
    [id*="cookiebanner" i],
    [class*="cookie-banner" i],
    [class*="cookie-consent" i],
    [class*="cookie-notice" i],
    [class*="gdpr-banner" i],
    [class*="lgpd-banner" i] {
      display: none !important;
      visibility: hidden !important;
      pointer-events: none !important;
    }
"#,
            );
        }

        let yt_skip = if cosmetic {
            r#"
  if (location.hostname.includes('youtube.com')) {
    const cleanYtAds = () => {
      const skipBtn = document.querySelector('.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern');
      if (skipBtn) skipBtn.click();
      const player = document.querySelector('.html5-video-player');
      if (player && player.classList.contains('ad-showing')) {
        const video = player.querySelector('video');
        if (video && isFinite(video.duration) && video.duration > 0) {
          video.muted = true;
          video.currentTime = video.duration;
        }
      }
    };
    setInterval(cleanYtAds, 500);
  }
"#
        } else {
            ""
        };

        let css_escaped = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".into());
        let nonce_escaped = serde_json::to_string(ipc_nonce).unwrap_or_else(|_| "\"\"".into());

        format!(
            r#"
(function() {{
  if (window.__aegisInitDone) return;
  window.__aegisInitDone = true;

  // Substitui marca "Microsoft Edge" por "Aegis Browser" em navigator.userAgentData
  try {{
    const origUad = navigator.userAgentData;
    if (origUad && Array.isArray(origUad.brands)) {{
      const mapBrands = (arr) => (arr || []).map((b) => ({{
        brand: b.brand === 'Microsoft Edge' ? 'Aegis Browser' : b.brand,
        version: b.version
      }}));
      const patchedUad = {{
        brands: mapBrands(origUad.brands),
        mobile: Boolean(origUad.mobile),
        platform: origUad.platform || 'Linux',
        getHighEntropyValues: async (hints) => {{
          const res = await origUad.getHighEntropyValues(hints);
          if (res && Array.isArray(res.brands)) res.brands = mapBrands(res.brands);
          if (res && Array.isArray(res.fullVersionList)) res.fullVersionList = mapBrands(res.fullVersionList);
          return res;
        }},
        toJSON: () => ({{
          brands: mapBrands(origUad.brands),
          mobile: Boolean(origUad.mobile),
          platform: origUad.platform || 'Linux'
        }})
      }};
      Object.defineProperty(navigator, 'userAgentData', {{
        get: () => patchedUad,
        configurable: true
      }});
    }}
  }} catch (_) {{}}

  const __AEGIS_NONCE = {nonce_escaped};
  function __aegisSend(kind, data) {{
    const msg = '__AEGIS_MSG__:' + __AEGIS_NONCE + ':' + kind + ':' + data;
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {{
      window.webkit.messageHandlers.aegis.postMessage(msg);
    }} else if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(msg);
    }}
  }}

  const AEGIS_CSS = {css_escaped};
  if (AEGIS_CSS.trim().length > 0) {{
    const injectStyle = () => {{
      if (document.getElementById('aegis-cosmetic-css')) return;
      const style = document.createElement('style');
      style.id = 'aegis-cosmetic-css';
      style.textContent = AEGIS_CSS;
      (document.head || document.documentElement).appendChild(style);
    }};
    if (document.readyState === 'loading') {{
      document.addEventListener('DOMContentLoaded', injectStyle, {{ once: true }});
    }} else {{
      injectStyle();
    }}
  }}

  // Peek (Shift + Clique abre link ao lado em tela dividida)
  document.addEventListener('click', function(e) {{
    if (!e.shiftKey || e.ctrlKey || e.altKey || e.metaKey || e.button !== 0) return;
    const a = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!a || !a.href) return;
    if (a.href.startsWith('http://') || a.href.startsWith('https://')) {{
      e.preventDefault();
      e.stopPropagation();
      __aegisSend('PEEK', a.href);
    }}
  }}, true);

  // Detecção leve de envio de login (0 polling, suporta logins de 1 e 2 etapas via sessionStorage)
  let lastSentCredKey = '';
  function findUserVal(scope, pEl) {{
    const uEl = Array.from(scope.querySelectorAll('input[type="email"], input[type="text"], input[type="tel"], input[name*="user" i], input[name*="email" i], input[name*="login" i], input[autocomplete="username"]'))
      .find(el => el !== pEl && el.value && el.value.trim().length >= 2 && el.value.trim().length <= 160);
    if (uEl) {{
      const v = uEl.value.trim();
      try {{ sessionStorage.setItem('__aegis_last_u', v); }} catch (_) {{}}
      return v;
    }}
    try {{ return sessionStorage.getItem('__aegis_last_u') || ''; }} catch (_) {{ return ''; }}
  }}
  function captureLoginFrom(root) {{
    try {{
      const scope = root && root.querySelectorAll ? root : document;
      const pEl = Array.from(scope.querySelectorAll('input[type="password"]')).find(el => el.value && el.value.length >= 3);
      if (!pEl) {{
        findUserVal(scope, null);
        return;
      }}
      const form = pEl.closest('form') || document;
      const username = findUserVal(form, pEl) || findUserVal(document, pEl);
      if (!username) return;
      const password = pEl.value;
      const key = location.hostname + '|' + username + '|' + password.length;
      if (key === lastSentCredKey) return;
      lastSentCredKey = key;
      __aegisSend('CRED', JSON.stringify({{ username, password }}));
    }} catch (_) {{}}
  }}
  document.addEventListener('submit', function(e) {{ captureLoginFrom(e.target); }}, true);
  document.addEventListener('keydown', function(e) {{
    if (e.key === 'Enter' && e.target && e.target.tagName === 'INPUT' && e.target.type === 'password') {{
      captureLoginFrom(e.target.closest('form') || document);
    }}
  }}, true);
  document.addEventListener('click', function(e) {{
    const btn = e.target && e.target.closest ? e.target.closest('button, input[type="submit"]') : null;
    if (btn && document.querySelector('input[type="password"]')) {{
      captureLoginFrom(btn.closest('form') || document);
    }}
  }}, true);
  {yt_skip}
}})();
"#
        )
    }

    /// Picture-in-Picture sob demanda (0 peso em background).
    pub fn pip_script(ipc_nonce: &str) -> String {
        let nonce_escaped = serde_json::to_string(ipc_nonce).unwrap_or_else(|_| "\"\"".into());
        format!(
            r#"
(async function() {{
  const __N = {nonce_escaped};
  function sendToast(m) {{
    const msg = '__AEGIS_MSG__:' + __N + ':TOAST:' + m;
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {{
      window.webkit.messageHandlers.aegis.postMessage(msg);
    }} else if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(msg);
    }}
  }}
  try {{
    if (document.pictureInPictureElement) {{
      await document.exitPictureInPicture();
      return;
    }}
    const videos = Array.from(document.querySelectorAll('video')).filter(v => v.readyState > 0 && v.videoWidth > 0);
    if (!videos.length) {{
      sendToast('Nenhum vídeo ativo encontrado nesta página');
      return;
    }}
    videos.sort((a, b) => (b.clientWidth * b.clientHeight) - (a.clientWidth * a.clientHeight));
    const target = videos[0];
    target.removeAttribute('disablePictureInPicture');
    await target.requestPictureInPicture();
  }} catch (err) {{
    sendToast('Não foi possível ativar Picture-in-Picture neste vídeo');
  }}
}})();
"#
        )
    }

    /// Volume individual por aba (0% a 200%), 100% sob demanda.
    /// Entre 0% e 100% usa apenas `el.volume` (zero custo e compatível com mídia CORS/DRM).
    /// Acima de 100% (boost até 200%) cria um AudioContext + GainNode leve sob demanda.
    pub fn tab_volume_script(volume_pct: u16) -> String {
        let clamped = volume_pct.min(200);
        let gain = (clamped as f64) / 100.0;
        format!(
            r#"
(function() {{
  const target = {gain:.2};
  window.__aegisTabVol = target;

  function applyMedia(el) {{
    if (!el) return;
    try {{
      if (el.__aegisGain) {{
        if (window.__aegisAudioCtx && window.__aegisAudioCtx.state === 'suspended') {{
          window.__aegisAudioCtx.resume().catch(() => {{}});
        }}
        el.volume = 1.0;
        el.__aegisGain.gain.value = target;
        return;
      }}
      if (target > 1.0) {{
        const Ctx = window.AudioContext || window.webkitAudioContext;
        if (Ctx) {{
          if (!window.__aegisAudioCtx) {{
            window.__aegisAudioCtx = new Ctx();
          }}
          const ctx = window.__aegisAudioCtx;
          if (ctx.state === 'suspended') ctx.resume().catch(() => {{}});
          const src = ctx.createMediaElementSource(el);
          const g = ctx.createGain();
          g.gain.value = target;
          src.connect(g);
          g.connect(ctx.destination);
          el.__aegisGain = g;
          el.volume = 1.0;
          return;
        }}
      }}
      el.volume = Math.max(0, Math.min(1, target));
    }} catch (_) {{
      try {{ el.volume = Math.max(0, Math.min(1, target)); }} catch (__) {{}}
    }}
  }}

  function applyAll() {{
    document.querySelectorAll('video, audio').forEach(applyMedia);
  }}
  applyAll();

  if (target === 1.0) {{
    if (window.__aegisVolObserver) {{
      window.__aegisVolObserver.disconnect();
      window.__aegisVolObserver = null;
    }}
  }} else if (!window.__aegisVolObserver && document.documentElement) {{
    const obs = new MutationObserver(() => {{
      if (typeof window.__aegisTabVol === 'number' && window.__aegisTabVol !== 1.0) {{
        document.querySelectorAll('video, audio').forEach(applyMedia);
      }}
    }});
    obs.observe(document.documentElement, {{ childList: true, subtree: true }});
    window.__aegisVolObserver = obs;
  }}
}})();
"#
        )
    }

    /// Modo Escuro sob demanda para qualquer site (0 peso quando desligado).
    /// Inverte apenas o fundo/texto e preserva cores reais de fotos, vídeos, canvas e iframes.
    pub fn site_dark_mode_script(enabled: bool) -> &'static str {
        if enabled {
            r#"
(function() {
  window.__aegisForcedDark = true;
  let s = document.getElementById('aegis-forced-dark-css');
  if (!s) {
    s = document.createElement('style');
    s.id = 'aegis-forced-dark-css';
    (document.head || document.documentElement).appendChild(s);
  }
  s.textContent = `
    html {
      filter: invert(0.92) hue-rotate(180deg) !important;
      background-color: #141415 !important;
    }
    img, video, canvas, svg image, iframe, [style*="background-image"] {
      filter: invert(1) hue-rotate(180deg) !important;
    }
    [style*="background-image"] img,
    [style*="background-image"] video,
    [style*="background-image"] canvas,
    [style*="background-image"] iframe {
      filter: none !important;
    }
  `;
  const SHADOW_CSS = 'img, video, canvas, svg image, [style*="background-image"] { filter: invert(1) hue-rotate(180deg) !important; } [style*="background-image"] img, [style*="background-image"] video, [style*="background-image"] canvas { filter: none !important; }';
  function patchShadowRoot(sr, host) {
    if (!sr || !window.__aegisForcedDark) return;
    if (host && host.closest && host.closest('[style*="background-image"]')) return;
    if (!sr.getElementById('aegis-shadow-dark-fix')) {
      const st = document.createElement('style');
      st.id = 'aegis-shadow-dark-fix';
      st.textContent = SHADOW_CSS;
      sr.appendChild(st);
    }
  }
  function fixShadows(root) {
    if (!root || !root.querySelectorAll) return;
    root.querySelectorAll('*').forEach((el) => {
      if (el.shadowRoot) {
        patchShadowRoot(el.shadowRoot, el);
        fixShadows(el.shadowRoot);
      }
    });
  }
  fixShadows(document);
  if (!window.__aegisShadowHooked && Element.prototype.attachShadow) {
    window.__aegisShadowHooked = true;
    const origAttach = Element.prototype.attachShadow;
    Element.prototype.attachShadow = function(init) {
      const sr = origAttach.call(this, init);
      if (window.__aegisForcedDark && sr) {
        patchShadowRoot(sr, this);
      }
      return sr;
    };
  }
  if (!window.__aegisDarkShadowObs && document.documentElement) {
    const obs = new MutationObserver((muts) => {
      if (!window.__aegisForcedDark) return;
      for (const m of muts) {
        for (const n of m.addedNodes) {
          if (n.nodeType === 1) {
            if (n.shadowRoot) {
              patchShadowRoot(n.shadowRoot, n);
              fixShadows(n.shadowRoot);
            }
            if (n.querySelectorAll) fixShadows(n);
          }
        }
      }
    });
    obs.observe(document.documentElement, { childList: true, subtree: true });
    window.__aegisDarkShadowObs = obs;
  }
})();
"#
        } else {
            r#"
(function() {
  window.__aegisForcedDark = false;
  const s = document.getElementById('aegis-forced-dark-css');
  if (s) s.remove();
  if (window.__aegisDarkShadowObs) {
    window.__aegisDarkShadowObs.disconnect();
    window.__aegisDarkShadowObs = null;
  }
  function cleanShadows(root) {
    if (!root || !root.querySelectorAll) return;
    root.querySelectorAll('*').forEach((el) => {
      if (el.shadowRoot) {
        const st = el.shadowRoot.getElementById('aegis-shadow-dark-fix');
        if (st) st.remove();
        cleanShadows(el.shadowRoot);
      }
    });
  }
  cleanShadows(document);
})();
"#
        }
    }

    /// SponsorBlock leve sob demanda — injetado SOMENTE em youtube.com/watch quando há trechos de patrocínio.
    pub fn sponsorblock_script(video_id: &str, segments: &[(f64, f64)], ipc_nonce: &str) -> String {
        let seg_json = serde_json::to_string(segments).unwrap_or_else(|_| "[]".into());
        let vid_json = serde_json::to_string(video_id).unwrap_or_else(|_| "\"\"".into());
        let nonce_json = serde_json::to_string(ipc_nonce).unwrap_or_else(|_| "\"\"".into());
        format!(
            r#"
(function() {{
  const __N = {nonce_json};
  window.__aegisSbVid = {vid_json};
  window.__aegisSbSegs = {seg_json};
  window.__aegisSbLastSkip = -1;

  if (window.__aegisSbBound) return;
  window.__aegisSbBound = true;

  function checkSponsor() {{
    const segs = window.__aegisSbSegs;
    if (!segs || !segs.length) return;
    if (!location.href.includes(window.__aegisSbVid)) return;
    const v = document.querySelector('video.html5-main-video') || document.querySelector('video');
    if (!v || v.paused || !isFinite(v.currentTime)) return;
    const t = v.currentTime;
    for (let i = 0; i < segs.length; i++) {{
      const [start, end] = segs[i];
      if (t >= start && t < end - 0.4) {{
        if (Math.abs(window.__aegisSbLastSkip - end) > 0.5) {{
          window.__aegisSbLastSkip = end;
          v.currentTime = end;
          const msg = '__AEGIS_MSG__:' + __N + ':TOAST:Patrocínio pulado automaticamente (SponsorBlock)';
          if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {{
            window.webkit.messageHandlers.aegis.postMessage(msg);
          }} else if (window.chrome && window.chrome.webview) {{
            window.chrome.webview.postMessage(msg);
          }}
        }}
        break;
      }}
    }}
  }}

  setInterval(checkSponsor, 650);
}})();
"#
        )
    }

    /// Coleta nós de texto visíveis sob demanda para tradução de página em qualquer idioma.
    /// Se a página já estiver traduzida, restaura os originais primeiro para nunca traduzir em cima de outra tradução.
    pub fn translate_collect_script(target_lang: &str, ipc_nonce: &str) -> String {
        let tl_json = serde_json::to_string(target_lang).unwrap_or_else(|_| "\"pt\"".into());
        let nonce_json = serde_json::to_string(ipc_nonce).unwrap_or_else(|_| "\"\"".into());
        format!(
            r#"
(function() {{
  const __N = {nonce_json};
  function send(k, d) {{
    const msg = '__AEGIS_MSG__:' + __N + ':' + k + ':' + d;
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {{
      window.webkit.messageHandlers.aegis.postMessage(msg);
    }} else if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(msg);
    }}
  }}
  if (window.__aegisTranslated && Array.isArray(window.__aegisOrigNodes)) {{
    for (const item of window.__aegisOrigNodes) {{
      if (item.node && item.node.parentNode) item.node.nodeValue = item.orig;
    }}
    window.__aegisTranslated = false;
    window.__aegisOrigNodes = null;
  }}

  const skipTags = new Set(['SCRIPT','STYLE','NOSCRIPT','CODE','PRE','KBD','SAMP','TEXTAREA','INPUT','SELECT','SVG','MATH']);
  const walker = document.createTreeWalker(document.body || document.documentElement, NodeFilter.SHOW_TEXT);
  const nodes = [];
  const payload = [];
  let n;
  while ((n = walker.nextNode()) && payload.length < 180) {{
    const p = n.parentElement;
    if (!p || skipTags.has(p.tagName) || p.isContentEditable) continue;
    const txt = (n.nodeValue || '').trim();
    if (txt.length < 3 || txt.length > 600) continue;
    if (/^[\d\s.,:%$€£R+\-*/=<>!?@#()\[\]{{}}|\\/_]+$/.test(txt)) continue;
    const idx = nodes.length;
    nodes.push({{ node: n, orig: n.nodeValue }});
    payload.push([idx, txt]);
  }}

  if (!payload.length) {{
    send('TOAST', 'Nenhum texto elegível encontrado para tradução');
    return;
  }}

  window.__aegisOrigNodes = nodes;
  send('TRANSLATE', JSON.stringify({{ lang: {tl_json}, items: payload }}));
}})();
"#
        )
    }

    /// Restaura o texto original da página traduzida sob demanda.
    pub fn translate_restore_script(ipc_nonce: &str) -> String {
        let nonce_json = serde_json::to_string(ipc_nonce).unwrap_or_else(|_| "\"\"".into());
        format!(
            r#"
(function() {{
  const __N = {nonce_json};
  function sendToast(m) {{
    const msg = '__AEGIS_MSG__:' + __N + ':TOAST:' + m;
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {{
      window.webkit.messageHandlers.aegis.postMessage(msg);
    }} else if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(msg);
    }}
  }}
  if (window.__aegisTranslated && Array.isArray(window.__aegisOrigNodes)) {{
    for (const item of window.__aegisOrigNodes) {{
      if (item.node && item.node.parentNode) item.node.nodeValue = item.orig;
    }}
    window.__aegisTranslated = false;
    window.__aegisOrigNodes = null;
    sendToast('Texto original da página restaurado');
  }} else {{
    sendToast('Esta página já está no idioma original');
  }}
}})();
"#
        )
    }

    /// Aplica traduções recebidas do Rust diretamente nos nós coletados.
    pub fn translate_apply_script(translations: &[(usize, String)]) -> String {
        let json = serde_json::to_string(translations).unwrap_or_else(|_| "[]".into());
        format!(
            r#"
(function() {{
  const pairs = {json};
  const nodes = window.__aegisOrigNodes;
  if (!Array.isArray(nodes)) return;
  for (const [idx, text] of pairs) {{
    const entry = nodes[idx];
    if (entry && entry.node && entry.node.parentNode && text) {{
      const lead = entry.orig.match(/^\s*/)[0] || '';
      const trail = entry.orig.match(/\s*$/)[0] || '';
      entry.node.nodeValue = lead + text + trail;
    }}
  }}
  window.__aegisTranslated = true;
}})();
"#
        )
    }

    /// Preenche usuário e senha no formulário de login ativo sob demanda (compatível com React/Vue/HTML padrão).
    pub fn password_fill_script(username: &str, password: &str, ipc_nonce: &str) -> String {
        let u_json = serde_json::to_string(username).unwrap_or_else(|_| "\"\"".into());
        let p_json = serde_json::to_string(password).unwrap_or_else(|_| "\"\"".into());
        let nonce_json = serde_json::to_string(ipc_nonce).unwrap_or_else(|_| "\"\"".into());
        format!(
            r#"
(function() {{
  const __N = {nonce_json};
  function sendToast(m) {{
    const msg = '__AEGIS_MSG__:' + __N + ':TOAST:' + m;
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {{
      window.webkit.messageHandlers.aegis.postMessage(msg);
    }} else if (window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage(msg);
    }}
  }}
  const user = {u_json};
  const pass = {p_json};
  function setVal(el, val) {{
    if (!el) return;
    const proto = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value');
    if (proto && proto.set) proto.set.call(el, val);
    else el.value = val;
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
  }}
  const passInputs = Array.from(document.querySelectorAll('input[type="password"]')).filter(el => el.offsetParent !== null);
  const pEl = passInputs[0] || document.querySelector('input[type="password"]');
  const form = pEl ? pEl.closest('form') : document;
  const userCandidates = Array.from((form || document).querySelectorAll('input[type="email"], input[type="text"], input[name*="user" i], input[name*="email" i], input[name*="login" i]')).filter(el => el.offsetParent !== null && !el.disabled && !el.readOnly);
  const uEl = userCandidates[0] || null;
  if (uEl) setVal(uEl, user);
  if (pEl) setVal(pEl, pass);
  if (!uEl && !pEl) {{
    sendToast('Nenhum campo de login encontrado nesta página');
  }} else {{
    sendToast('Credenciais preenchidas no formulário');
  }}
}})();
"#
        )
    }
}

/// Extrai o ID de vídeo de uma URL do YouTube (ex: youtube.com/watch?v=dQw4w9WgXcQ).
pub fn extract_youtube_video_id(raw_url: &str) -> Option<String> {
    let parsed = url::Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?.to_lowercase();
    if host.contains("youtube.com") && parsed.path().starts_with("/watch") {
        for (k, v) in parsed.query_pairs() {
            if k == "v" && v.len() >= 8 && v.len() <= 20 {
                return Some(v.into_owned());
            }
        }
    }
    None
}

/// Remove parâmetros espiões de rastreamento de URLs sem quebrar parâmetros funcionais.
pub fn strip_tracking_params(raw_url: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(raw_url) else {
        return raw_url.to_string();
    };
    if parsed.query().is_none() {
        return raw_url.to_string();
    }

    const TRACKERS: &[&str] = &[
        "utm_source",
        "utm_medium",
        "utm_campaign",
        "utm_term",
        "utm_content",
        "utm_id",
        "fbclid",
        "gclid",
        "dclid",
        "gbraid",
        "wbraid",
        "yclid",
        "msclkid",
        "mc_cid",
        "mc_eid",
        "igshid",
        "ref_src",
        "ref_url",
        "_hsenc",
        "_hsmi",
        "mkt_tok",
        "vero_id",
    ];

    let mut changed = false;
    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| {
            let low = k.to_lowercase();
            let is_tracker = TRACKERS.contains(&low.as_str()) || low.starts_with("utm_");
            if is_tracker {
                changed = true;
            }
            !is_tracker
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    if !changed {
        return raw_url.to_string();
    }

    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut ser = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in kept {
            ser.append_pair(&k, &v);
        }
        parsed.set_query(Some(&ser.finish()));
    }
    parsed.to_string()
}

pub fn normalize_domain(raw: &str) -> String {
    let trimmed = raw.trim().to_lowercase();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(&trimmed);
    let host_only = without_scheme.split('/').next().unwrap_or("");
    let no_port = host_only.split(':').next().unwrap_or("");
    no_port.trim_start_matches("www.").trim_matches('.').to_string()
}

pub fn extract_domain(url_str: &str) -> String {
    if let Ok(parsed) = url::Url::parse(url_str) {
        if let Some(h) = parsed.host_str() {
            return normalize_domain(h);
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn adblock_blocks_domains_subdomains_and_respects_whitelist() {
        let engine = AdBlockEngine::new(
            PathBuf::from("."),
            0,
            0,
            0,
            vec!["exemplo-liberado.com".to_string()],
            vec!["custom-tracker.test".to_string()],
            true,
        );
        assert!(engine.should_block_host("doubleclick.net"));
        assert!(engine.should_block_host("sub.ads.doubleclick.net"));
        assert!(engine.should_block_host("custom-tracker.test"));
        assert!(!engine.should_block_host("github.com"));
        assert!(!engine.should_block_host("localhost"));
        assert!(!engine.should_block_url(
            "https://doubleclick.net/pagead/ad.js",
            "exemplo-liberado.com"
        ));
        assert!(engine.should_block_url(
            "https://youtube.com/pagead/viewthroughconversion",
            "youtube.com"
        ));
    }

    #[test]
    fn extracts_youtube_video_id_only_on_watch_urls() {
        assert_eq!(
            extract_youtube_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=12s").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(extract_youtube_video_id("https://www.youtube.com/"), None);
        assert_eq!(extract_youtube_video_id("https://github.com/watch?v=dQw4w9WgXcQ"), None);
    }
}
