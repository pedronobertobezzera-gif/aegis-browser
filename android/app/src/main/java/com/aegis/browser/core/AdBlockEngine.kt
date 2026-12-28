package com.aegis.browser.core

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong

class AdBlockEngine(
    initialEnabled: Boolean,
    initialTotal: Long,
    initialAllowed: List<String>,
    initialCustom: List<String>
) {
    private val enabled = AtomicBoolean(initialEnabled)
    private val totalBlocked = AtomicLong(initialTotal)
    private val builtInDomains = HashSet<String>(DEFAULT_AD_DOMAINS)
    private val remoteDomains = ConcurrentHashMap.newKeySet<String>()
    private val customDomains = ConcurrentHashMap.newKeySet<String>().apply { addAll(initialCustom) }
    private val allowedSites = ConcurrentHashMap.newKeySet<String>().apply { addAll(initialAllowed) }
    private val tabCounts = ConcurrentHashMap<String, AtomicLong>()

    fun isEnabled(): Boolean = enabled.get()
    fun setEnabled(v: Boolean) = enabled.set(v)
    fun totalBlocked(): Long = totalBlocked.get()
    fun rulesCount(): Int = builtInDomains.size + remoteDomains.size + customDomains.size

    fun isSiteAllowed(domain: String): Boolean = allowedSites.contains(domain.lowercase())
    fun setSiteAllowed(domain: String, allow: Boolean) {
        val d = domain.lowercase()
        if (d.isEmpty()) return
        if (allow) allowedSites.add(d) else allowedSites.remove(d)
    }
    fun allowedSitesList(): List<String> = allowedSites.sorted()

    fun addCustomDomain(domain: String) {
        val d = domain.trim().lowercase().removePrefix("www.")
        if (d.isNotEmpty() && d.contains('.')) customDomains.add(d)
    }
    fun removeCustomDomain(domain: String) {
        customDomains.remove(domain.trim().lowercase())
    }
    fun customDomainsList(): List<String> = customDomains.sorted()

    fun mergeRemoteDomains(domains: Collection<String>): Int {
        remoteDomains.addAll(domains)
        return rulesCount()
    }

    fun tabCount(tabId: String): Long = tabCounts[tabId]?.get() ?: 0L
    fun resetTabCount(tabId: String) { tabCounts[tabId] = AtomicLong(0) }
    fun removeTabCount(tabId: String) { tabCounts.remove(tabId) }

    fun recordBlock(tabId: String?) {
        totalBlocked.incrementAndGet()
        if (tabId != null) {
            tabCounts.computeIfAbsent(tabId) { AtomicLong(0) }.incrementAndGet()
        }
    }

    fun shouldBlockHost(host: String): Boolean {
        val clean = host.trim().lowercase().removePrefix("www.")
        if (clean.isEmpty()) return false
        var cur = clean
        while (true) {
            if (customDomains.contains(cur) || builtInDomains.contains(cur) || remoteDomains.contains(cur)) {
                return true
            }
            val dot = cur.indexOf('.')
            if (dot < 0 || dot == cur.length - 1) break
            cur = cur.substring(dot + 1)
        }
        return false
    }

    fun shouldBlockUrl(resourceUrl: String, pageDomain: String): Boolean {
        if (!enabled.get()) return false
        if (pageDomain.isNotEmpty() && isSiteAllowed(pageDomain)) return false
        val host = Security.extractDomain(resourceUrl)
        if (host.isEmpty()) return false
        return shouldBlockHost(host)
    }

    companion object {
        fun extractYouTubeVideoId(url: String): String? {
            if (!url.contains("youtube.com/watch") && !url.contains("youtu.be/")) return null
            val m = Regex("(?:[?&]v=|youtu\\.be/)([A-Za-z0-9_-]{11})").find(url)
            return m?.groupValues?.get(1)
        }

        fun cosmeticAndCookieScript(cosmetic: Boolean, blockCookies: Boolean): String {
            val css = buildString {
                if (cosmetic) {
                    append(
                        ".ad-container,.ad-banner,.ad-slot,.adsbygoogle,ins.adsbygoogle," +
                            "[id^=\"google_ads_\"],[class*=\"sponsored-ad\"],[data-ad-slot]," +
                            "ytd-ad-slot-renderer,ytm-promoted-sparkles-web-renderer," +
                            ".ytp-ad-overlay-container,.ytp-ad-text-overlay" +
                            "{display:none!important;visibility:hidden!important;height:0!important;}"
                    )
                }
                if (blockCookies) {
                    append(
                        "#onetrust-consent-sdk,#CybotCookiebotDialog,.qc-cmp2-container," +
                            "[id*=\"cookie-banner\"],[class*=\"cookie-banner\"],[id*=\"cookie-consent\"]," +
                            "[class*=\"cookie-consent\"],.cc-window,.osano-cm-window" +
                            "{display:none!important;}"
                    )
                }
            }
            if (css.isEmpty()) return ""
            val escaped = css.replace("\\", "\\\\").replace("'", "\\'")
            return """
                (function(){
                  if(document.getElementById('aegis-cosmetic-css')) return;
                  var s=document.createElement('style');
                  s.id='aegis-cosmetic-css';
                  s.textContent='$escaped';
                  (document.head||document.documentElement).appendChild(s);
                })();
            """.trimIndent()
        }

        fun siteDarkModeScript(enabled: Boolean): String {
            return if (enabled) {
                """
                (function(){
                  var s=document.getElementById('aegis-dark-css');
                  if(!s){s=document.createElement('style');s.id='aegis-dark-css';(document.head||document.documentElement).appendChild(s);}
                  s.textContent='html{filter:invert(0.92) hue-rotate(180deg)!important;background:#141415!important;}img,video,picture,canvas,iframe,[style*="background-image"]{filter:invert(1) hue-rotate(180deg)!important;}';
                })();
                """.trimIndent()
            } else {
                "(function(){var s=document.getElementById('aegis-dark-css');if(s)s.remove();})();"
            }
        }

        fun sponsorBlockScript(videoId: String, segments: List<Pair<Double, Double>>): String {
            val arr = segments.joinToString(",") { "[${it.first},${it.second}]" }
            return """
                (function(){
                  window.__aegisSbVid='$videoId';
                  window.__aegisSbSegs=[$arr];
                  if(window.__aegisSbBound) return;
                  window.__aegisSbBound=true;
                  setInterval(function(){
                    if(!location.href.includes(window.__aegisSbVid)) return;
                    var v=document.querySelector('video');
                    if(!v||v.paused||!isFinite(v.currentTime)) return;
                    var t=v.currentTime;
                    for(var i=0;i<window.__aegisSbSegs.length;i++){
                      var seg=window.__aegisSbSegs[i];
                      if(t>=seg[0]&&t<seg[1]-0.4){v.currentTime=seg[1];break;}
                    }
                  },650);
                })();
            """.trimIndent()
        }

        fun translateCollectScript(targetLang: String): String = """
            (function(){
              if(window.__aegisTranslated && Array.isArray(window.__aegisOrigNodes)){
                for(var i=0;i<window.__aegisOrigNodes.length;i++){
                  var it=window.__aegisOrigNodes[i];
                  if(it.node&&it.node.parentNode) it.node.nodeValue=it.orig;
                }
                window.__aegisTranslated=false;
              }
              var skip={SCRIPT:1,STYLE:1,NOSCRIPT:1,CODE:1,PRE:1,TEXTAREA:1,INPUT:1,SELECT:1,SVG:1};
              var w=document.createTreeWalker(document.body||document.documentElement,NodeFilter.SHOW_TEXT);
              var nodes=[],items=[],n;
              while((n=w.nextNode())&&items.length<120){
                var p=n.parentElement;
                if(!p||skip[p.tagName]||p.isContentEditable) continue;
                var txt=(n.nodeValue||'').trim();
                if(txt.length<3||txt.length>500) continue;
                items.push([nodes.length,txt]);
                nodes.push({node:n,orig:n.nodeValue});
              }
              window.__aegisOrigNodes=nodes;
              if(window.AegisBridge&&items.length){
                window.AegisBridge.onTranslatePayload('$targetLang',JSON.stringify(items));
              }
            })();
        """.trimIndent()

        fun translateRestoreScript(): String = """
            (function(){
              if(window.__aegisTranslated && Array.isArray(window.__aegisOrigNodes)){
                for(var i=0;i<window.__aegisOrigNodes.length;i++){
                  var it=window.__aegisOrigNodes[i];
                  if(it.node&&it.node.parentNode) it.node.nodeValue=it.orig;
                }
                window.__aegisTranslated=false;
              }
            })();
        """.trimIndent()

        fun passwordFillScript(username: String, password: String): String {
            val u = org.json.JSONObject.quote(username)
            val p = org.json.JSONObject.quote(password)
            return """
                (function(){
                  function setV(el,v){
                    if(!el) return;
                    var d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');
                    if(d&&d.set) d.set.call(el,v); else el.value=v;
                    el.dispatchEvent(new Event('input',{bubbles:true}));
                    el.dispatchEvent(new Event('change',{bubbles:true}));
                  }
                  var pw=document.querySelector('input[type="password"]');
                  if(!pw) return;
                  var form=pw.form||document;
                  var usr=form.querySelector('input[type="email"],input[name*="user" i],input[name*="mail" i],input[type="text"]');
                  setV(usr,$u);
                  setV(pw,$p);
                })();
            """.trimIndent()
        }

        private val DEFAULT_AD_DOMAINS = listOf(
            "doubleclick.net", "googlesyndication.com", "googleadservices.com",
            "google-analytics.com", "googletagmanager.com", "adservice.google.com",
            "pagead2.googlesyndication.com", "ads.youtube.com", "adnxs.com",
            "adsrvr.org", "amazon-adsystem.com", "criteo.com", "criteo.net",
            "outbrain.com", "taboola.com", "pubmatic.com", "rubiconproject.com",
            "openx.net", "casalemedia.com", "scorecardresearch.com", "quantserve.com",
            "hotjar.com", "mixpanel.com", "segment.io", "clarity.microsoft.com",
            "bat.bing.com", "connect.facebook.net", "pixel.facebook.com",
            "analytics.tiktok.com", "ads.tiktok.com", "ads.twitter.com",
            "popads.net", "popcash.net", "propellerads.com", "exoclick.com",
            "mgid.com", "revcontent.com", "adsterra.com", "yieldmo.com",
            "moatads.com", "zedo.com", "smartadserver.com", "sharethrough.com",
            "bidswitch.net", "contextweb.com", "media.net", "indexww.com",
            "3lift.com", "teads.tv", "chartbeat.com", "newrelic.com", "bugsnag.com"
        )
    }
}
