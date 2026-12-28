package com.aegis.browser.ui

import android.annotation.SuppressLint
import android.app.DownloadManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.URLUtil
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import com.aegis.browser.R
import com.aegis.browser.core.AdBlockEngine
import com.aegis.browser.core.I18n
import com.aegis.browser.core.InternalPages
import com.aegis.browser.core.NetworkHelpers
import com.aegis.browser.core.Security
import com.aegis.browser.core.Storage
import org.json.JSONArray
import java.io.ByteArrayInputStream
import java.util.UUID
import java.util.concurrent.Executors

class MainActivity : AppCompatActivity() {

    private data class MobileTab(
        val id: String,
        val webView: WebView,
        val isIncognito: Boolean,
        var url: String = "aegis://newtab",
        var title: String = "Aegis Browser",
        var isInternal: Boolean = true,
        var isLoading: Boolean = false,
        var desktopMode: Boolean = false
    )

    private lateinit var storage: Storage
    private lateinit var adblock: AdBlockEngine
    private lateinit var logoUri: String

    private lateinit var progressBar: ProgressBar
    private lateinit var swipeRefresh: SwipeRefreshLayout
    private lateinit var webContainer: FrameLayout
    private lateinit var fullscreenContainer: FrameLayout
    private lateinit var bottomChrome: LinearLayout
    private lateinit var omniboxLock: TextView
    private lateinit var omniboxInput: EditText
    private lateinit var btnReload: TextView
    private lateinit var btnShield: TextView
    private lateinit var btnBack: TextView
    private lateinit var btnForward: TextView
    private lateinit var btnHome: TextView
    private lateinit var btnTabs: View
    private lateinit var txtTabCount: TextView
    private lateinit var btnMenu: TextView
    private lateinit var findBar: LinearLayout
    private lateinit var findInput: EditText

    private val tabs = mutableListOf<MobileTab>()
    private var activeTabId: String = ""
    private val bypassedDomains = mutableSetOf<String>()
    private val sponsorCache = mutableMapOf<String, List<Pair<Double, Double>>>()
    private val executor = Executors.newCachedThreadPool()

    private var customFullscreenView: View? = null
    private var customFullscreenCallback: WebChromeClient.CustomViewCallback? = null
    private var translateAuthorizedUntil: Long = 0L

    private fun t(key: String): String = I18n.t(storage.settings.uiLanguage, key)
    private fun activeTab(): MobileTab? = tabs.find { it.id == activeTabId } ?: tabs.firstOrNull()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        storage = Storage(this)
        adblock = AdBlockEngine(
            initialEnabled = storage.settings.adblockEnabled,
            initialTotal = storage.adblockTotal,
            initialAllowed = storage.allowedSites,
            initialCustom = storage.customAdDomains
        )
        logoUri = try {
            assets.open("logo_data_uri.txt").bufferedReader().use { it.readText().trim() }
        } catch (_: Exception) {
            ""
        }

        bindViews()
        applyLanguageToChrome()
        setupListeners()

        val startUrl = intent?.dataString?.takeIf {
            (it.startsWith("http://") || it.startsWith("https://")) && !Security.isDangerousScheme(it)
        }
        createTab(startUrl, incognito = false, switchTo = true)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val u = intent.dataString ?: return
        if ((u.startsWith("http://") || u.startsWith("https://")) && !Security.isDangerousScheme(u)) {
            createTab(u, incognito = false, switchTo = true)
        }
    }

    private fun bindViews() {
        progressBar = findViewById(R.id.progress_bar)
        swipeRefresh = findViewById(R.id.swipe_refresh)
        webContainer = findViewById(R.id.webview_container)
        fullscreenContainer = findViewById(R.id.fullscreen_container)
        bottomChrome = findViewById(R.id.bottom_chrome)
        omniboxLock = findViewById(R.id.omnibox_lock)
        omniboxInput = findViewById(R.id.omnibox_input)
        btnReload = findViewById(R.id.btn_reload)
        btnShield = findViewById(R.id.btn_shield)
        btnBack = findViewById(R.id.btn_back)
        btnForward = findViewById(R.id.btn_forward)
        btnHome = findViewById(R.id.btn_home)
        btnTabs = findViewById(R.id.btn_tabs)
        txtTabCount = findViewById(R.id.txt_tab_count)
        btnMenu = findViewById(R.id.btn_menu)
        findBar = findViewById(R.id.find_bar)
        findInput = findViewById(R.id.find_input)
    }

    private fun applyLanguageToChrome() {
        omniboxInput.hint = t("omnibox_ph")
        findInput.hint = t("find_ph")
    }

    private fun setupListeners() {
        swipeRefresh.setColorSchemeColors(ContextCompat.getColor(this, R.color.aegis_accent))
        swipeRefresh.setOnRefreshListener {
            val cur = activeTab()
            if (cur != null && !cur.isInternal) {
                cur.webView.reload()
            } else {
                swipeRefresh.isRefreshing = false
            }
        }

        omniboxInput.setOnEditorActionListener { v, actionId, event ->
            val go = actionId == EditorInfo.IME_ACTION_GO ||
                actionId == EditorInfo.IME_ACTION_SEARCH ||
                (event != null && event.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN)
            if (go) {
                val cur = activeTab()
                if (cur != null) {
                    navigateTab(cur, v.text.toString())
                    hideKeyboard(v)
                    v.clearFocus()
                }
                true
            } else false
        }

        btnReload.setOnClickListener {
            val cur = activeTab() ?: return@setOnClickListener
            if (cur.isInternal) renderNewTab(cur)
            else if (cur.isLoading) cur.webView.stopLoading()
            else cur.webView.reload()
        }

        btnBack.setOnClickListener {
            val cur = activeTab() ?: return@setOnClickListener
            if (!cur.isInternal && cur.webView.canGoBack()) cur.webView.goBack()
        }

        btnForward.setOnClickListener {
            val cur = activeTab() ?: return@setOnClickListener
            if (!cur.isInternal && cur.webView.canGoForward()) cur.webView.goForward()
        }

        btnHome.setOnClickListener {
            activeTab()?.let { renderNewTab(it) }
        }

        btnShield.setOnClickListener { showShieldDialog() }
        btnTabs.setOnClickListener { showTabSwitcherDialog() }
        btnMenu.setOnClickListener { showMainMenuDialog() }

        // Find in page
        findInput.setOnEditorActionListener { v, _, _ ->
            activeTab()?.webView?.findAllAsync(v.text.toString())
            true
        }
        findViewById<View>(R.id.btn_find_prev).setOnClickListener {
            activeTab()?.webView?.findNext(false)
        }
        findViewById<View>(R.id.btn_find_next).setOnClickListener {
            activeTab()?.webView?.findNext(true)
        }
        findViewById<View>(R.id.btn_find_close).setOnClickListener {
            findBar.visibility = View.GONE
            activeTab()?.webView?.clearMatches()
        }

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (customFullscreenView != null) {
                    exitFullscreen()
                    return
                }
                if (findBar.visibility == View.VISIBLE) {
                    findBar.visibility = View.GONE
                    activeTab()?.webView?.clearMatches()
                    return
                }
                val cur = activeTab()
                if (cur != null && !cur.isInternal && cur.webView.canGoBack()) {
                    cur.webView.goBack()
                } else {
                    isEnabled = false
                    onBackPressedDispatcher.onBackPressed()
                }
            }
        })
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun createTab(initialUrl: String?, incognito: Boolean, switchTo: Boolean): MobileTab {
        val tabId = UUID.randomUUID().toString()
        val wv = WebView(this)
        wv.layoutParams = FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.MATCH_PARENT
        )

        val tab = MobileTab(
            id = tabId,
            webView = wv,
            isIncognito = incognito,
            desktopMode = storage.settings.desktopModeDefault
        )

        wv.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = !incognito
            databaseEnabled = !incognito
            setSupportZoom(true)
            builtInZoomControls = true
            displayZoomControls = false
            useWideViewPort = true
            loadWithOverviewMode = true
            mediaPlaybackRequiresUserGesture = false
            allowFileAccess = false
            allowContentAccess = false
            mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
            userAgentString = Security.sanitizeMobileUserAgent(userAgentString, tab.desktopMode)
        }

        wv.addJavascriptInterface(AegisJsBridge(tab), "AegisBridge")

        wv.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(
                view: WebView?,
                request: WebResourceRequest?
            ): WebResourceResponse? {
                val resUrl = request?.url?.toString() ?: return null
                if (request.isForMainFrame) return null
                val pageDom = Security.extractDomain(tab.url)
                if (adblock.shouldBlockUrl(resUrl, pageDom)) {
                    adblock.recordBlock(tab.id)
                    storage.adblockTotal = adblock.totalBlocked()
                    runOnUiThread {
                        if (tab.id == activeTabId) updateChrome()
                    }
                    return WebResourceResponse("text/plain", "utf-8", ByteArrayInputStream(ByteArray(0)))
                }
                return super.shouldInterceptRequest(view, request)
            }

            override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                val target = request?.url?.toString() ?: return false
                if (Security.isDangerousScheme(target)) return true
                if (!target.startsWith("http://") && !target.startsWith("https://")) {
                    // Permite abrir links de apps externos (WhatsApp, tel:, mailto:) com segurança
                    return try {
                        startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(target)))
                        true
                    } catch (_: Exception) {
                        true
                    }
                }
                val dom = Security.extractDomain(target)
                if (adblock.isEnabled() && dom.isNotEmpty() && adblock.shouldBlockHost(dom) &&
                    !adblock.isSiteAllowed(dom) && !bypassedDomains.contains(dom)
                ) {
                    showBlockedPage(tab, target)
                    return true
                }
                if (storage.settings.stripTrackingParams) {
                    val clean = Security.stripTrackingParams(target)
                    if (clean != target) {
                        view?.loadUrl(clean)
                        return true
                    }
                }
                return false
            }

            override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                val u = url ?: return
                if (u.startsWith("https://aegis.local/")) return
                tab.url = u
                tab.isInternal = false
                tab.isLoading = true
                adblock.resetTabCount(tab.id)
                if (tab.id == activeTabId) updateChrome()
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                swipeRefresh.isRefreshing = false
                val u = url ?: return
                if (u.startsWith("https://aegis.local/")) {
                    tab.isLoading = false
                    if (tab.id == activeTabId) updateChrome()
                    return
                }
                tab.url = u
                tab.title = view?.title?.ifBlank { Security.extractDomain(u) } ?: Security.extractDomain(u)
                tab.isInternal = false
                tab.isLoading = false

                if (!tab.isIncognito) {
                    storage.recordVisit(u, tab.title)
                }

                val dom = Security.extractDomain(u)
                if (adblock.isEnabled() && !adblock.isSiteAllowed(dom)) {
                    val js = AdBlockEngine.cosmeticAndCookieScript(
                        storage.settings.cosmeticFiltering,
                        storage.settings.blockCookieBanners
                    )
                    if (js.isNotEmpty()) view?.evaluateJavascript(js, null)
                }
                if (storage.darkSites.contains(dom)) {
                    view?.evaluateJavascript(AdBlockEngine.siteDarkModeScript(true), null)
                }
                if (storage.settings.sponsorblockEnabled) {
                    val vid = AdBlockEngine.extractYouTubeVideoId(u)
                    if (vid != null) injectSponsorBlock(tab, vid)
                }
                if (tab.id == activeTabId) updateChrome()
            }

            override fun onReceivedError(
                view: WebView?,
                request: WebResourceRequest?,
                error: WebResourceError?
            ) {
                if (request?.isForMainFrame != true) return
                val failed = request.url?.toString() ?: return
                if (failed.startsWith("https://aegis.local/")) return
                val desc = error?.description?.toString() ?: "Connection error"
                val code = "AEGIS_ERR_${error?.errorCode ?: 0}"
                tab.isInternal = true
                tab.isLoading = false
                tab.url = failed
                val html = InternalPages.errorHtml(logoUri, storage.settings.uiLanguage, failed, code, desc)
                view?.loadDataWithBaseURL("https://aegis.local/error", html, "text/html", "utf-8", null)
                if (tab.id == activeTabId) updateChrome()
            }
        }

        wv.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView?, newProgress: Int) {
                if (tab.id != activeTabId) return
                if (newProgress in 1..99 && !tab.isInternal) {
                    progressBar.visibility = View.VISIBLE
                    progressBar.progress = newProgress
                } else {
                    progressBar.visibility = View.GONE
                }
            }

            override fun onReceivedTitle(view: WebView?, title: String?) {
                if (!tab.isInternal && !title.isNullOrBlank()) {
                    tab.title = title
                }
            }

            override fun onShowCustomView(view: View?, callback: CustomViewCallback?) {
                if (view == null) return
                customFullscreenView = view
                customFullscreenCallback = callback
                fullscreenContainer.removeAllViews()
                fullscreenContainer.addView(view)
                fullscreenContainer.visibility = View.VISIBLE
            }

            override fun onHideCustomView() {
                exitFullscreen()
            }
        }

        wv.setDownloadListener { dlUrl, userAgent, contentDisposition, mimeType, _ ->
            handleDownloadRequest(dlUrl, userAgent, contentDisposition, mimeType)
        }

        tabs.add(tab)
        webContainer.addView(wv)

        if (switchTo) switchTab(tab.id)

        if (initialUrl.isNullOrBlank() || initialUrl.startsWith("aegis://")) {
            renderNewTab(tab)
        } else {
            navigateTab(tab, initialUrl)
        }
        updateChrome()
        return tab
    }

    private fun switchTab(id: String) {
        activeTabId = id
        for (tab in tabs) {
            tab.webView.visibility = if (tab.id == id) View.VISIBLE else View.GONE
        }
        updateChrome()
    }

    private fun closeTab(id: String) {
        val idx = tabs.indexOfFirst { it.id == id }
        if (idx < 0) return
        val removed = tabs.removeAt(idx)
        webContainer.removeView(removed.webView)
        if (removed.isIncognito) {
            removed.webView.clearHistory()
            removed.webView.clearCache(true)
            CookieManager.getInstance().removeSessionCookies(null)
        }
        removed.webView.destroy()
        adblock.removeTabCount(id)

        if (tabs.isEmpty()) {
            createTab(null, incognito = false, switchTo = true)
        } else if (activeTabId == id) {
            switchTab(tabs[idx.coerceAtMost(tabs.lastIndex)].id)
        } else {
            updateChrome()
        }
    }

    private fun renderNewTab(tab: MobileTab) {
        tab.url = "aegis://newtab"
        tab.title = if (tab.isIncognito) t("incognito") else t("new_tab")
        tab.isInternal = true
        tab.isLoading = false
        val html = InternalPages.newTabHtml(
            logoUri = logoUri,
            lang = storage.settings.uiLanguage,
            isIncognito = tab.isIncognito,
            totalBlocked = adblock.totalBlocked(),
            rulesCount = adblock.rulesCount(),
            topSites = storage.topSites
        )
        tab.webView.loadDataWithBaseURL("https://aegis.local/newtab", html, "text/html", "utf-8", null)
        if (tab.id == activeTabId) updateChrome()
    }

    private fun showBlockedPage(tab: MobileTab, blockedUrl: String) {
        tab.url = blockedUrl
        tab.title = t("blocked_title")
        tab.isInternal = true
        tab.isLoading = false
        val html = InternalPages.blockedHtml(storage.settings.uiLanguage, blockedUrl)
        tab.webView.loadDataWithBaseURL("https://aegis.local/blocked", html, "text/html", "utf-8", null)
        if (tab.id == activeTabId) updateChrome()
    }

    private fun navigateTab(tab: MobileTab, rawInput: String) {
        var resolved = Security.resolveOmniboxInput(rawInput, storage.settings.searchEngine)
        if (resolved == "aegis://newtab") {
            renderNewTab(tab)
            return
        }
        if (storage.settings.stripTrackingParams && (resolved.startsWith("http://") || resolved.startsWith("https://"))) {
            resolved = Security.stripTrackingParams(resolved)
        }
        val dom = Security.extractDomain(resolved)
        if (adblock.isEnabled() && dom.isNotEmpty() && adblock.shouldBlockHost(dom) &&
            !adblock.isSiteAllowed(dom) && !bypassedDomains.contains(dom)
        ) {
            showBlockedPage(tab, resolved)
            return
        }
        tab.isInternal = false
        tab.url = resolved
        tab.webView.loadUrl(resolved)
        if (tab.id == activeTabId) updateChrome()
    }

    private fun updateChrome() {
        val cur = activeTab() ?: return
        txtTabCount.text = tabs.size.toString()
        bottomChrome.setBackgroundColor(
            ContextCompat.getColor(
                this,
                if (cur.isIncognito) R.color.aegis_incognito else R.color.aegis_surface
            )
        )

        if (!omniboxInput.hasFocus()) {
            omniboxInput.setText(if (cur.isInternal && cur.url == "aegis://newtab") "" else cur.url)
        }
        omniboxLock.setTextColor(
            ContextCompat.getColor(
                this,
                when {
                    cur.isInternal -> R.color.aegis_muted
                    cur.url.startsWith("https://") -> R.color.aegis_accent
                    else -> R.color.aegis_danger
                }
            )
        )
        btnReload.text = if (cur.isLoading) "✕" else "↻"
        btnBack.alpha = if (!cur.isInternal && cur.webView.canGoBack()) 1f else 0.35f
        btnForward.alpha = if (!cur.isInternal && cur.webView.canGoForward()) 1f else 0.35f
        btnShield.text = adblock.tabCount(cur.id).toString()
        btnShield.alpha = if (adblock.isEnabled()) 1f else 0.45f
    }

    private fun handleDownloadRequest(
        dlUrl: String,
        userAgent: String,
        contentDisposition: String,
        mimeType: String
    ) {
        if (Security.isDangerousScheme(dlUrl)) return
        val filename = URLUtil.guessFileName(dlUrl, contentDisposition, mimeType)
        val dom = Security.extractDomain(dlUrl)
        val riskReason = when {
            dom.isNotEmpty() && adblock.shouldBlockHost(dom) && !adblock.isSiteAllowed(dom) ->
                "Domínio suspeito: $dom"
            Security.isDangerousDownloadExt(filename) ->
                "Arquivo executável/instalador ($filename)"
            dlUrl.startsWith("http://") ->
                "Conexão HTTP sem criptografia"
            else -> null
        }

        if (riskReason != null) {
            val rec = storage.addDownload(dlUrl, filename, "blocked_risk", riskReason)
            AlertDialog.Builder(this)
                .setTitle(t("risk_title"))
                .setMessage("$filename\n\n$riskReason")
                .setNegativeButton(t("cancel"), null)
                .setPositiveButton(t("download_anyway")) { _, _ ->
                    rec.status = "completed"
                    storage.save()
                    enqueueSystemDownload(dlUrl, filename, userAgent, mimeType)
                }
                .show()
        } else {
            storage.addDownload(dlUrl, filename, "completed", null)
            enqueueSystemDownload(dlUrl, filename, userAgent, mimeType)
        }
    }

    private fun enqueueSystemDownload(dlUrl: String, filename: String, userAgent: String, mimeType: String) {
        try {
            val req = DownloadManager.Request(Uri.parse(dlUrl)).apply {
                setTitle(filename)
                setDescription("Aegis Browser")
                setMimeType(mimeType)
                addRequestHeader("User-Agent", userAgent)
                val cookies = CookieManager.getInstance().getCookie(dlUrl)
                if (!cookies.isNullOrEmpty()) addRequestHeader("Cookie", cookies)
                setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, filename)
            }
            val dm = getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
            dm.enqueue(req)
            Toast.makeText(this, "Download: $filename", Toast.LENGTH_SHORT).show()
        } catch (e: Exception) {
            Toast.makeText(this, "Erro no download: ${e.message}", Toast.LENGTH_SHORT).show()
        }
    }

    private fun injectSponsorBlock(tab: MobileTab, videoId: String) {
        val cached = sponsorCache[videoId]
        if (cached != null) {
            if (cached.isNotEmpty()) {
                tab.webView.evaluateJavascript(AdBlockEngine.sponsorBlockScript(videoId, cached), null)
            }
            return
        }
        executor.execute {
            val segs = NetworkHelpers.fetchSponsorBlockSegments(videoId)
            sponsorCache[videoId] = segs
            if (segs.isNotEmpty()) {
                runOnUiThread {
                    tab.webView.evaluateJavascript(AdBlockEngine.sponsorBlockScript(videoId, segs), null)
                }
            }
        }
    }

    private fun exitFullscreen() {
        customFullscreenView?.let { fullscreenContainer.removeView(it) }
        customFullscreenView = null
        fullscreenContainer.visibility = View.GONE
        customFullscreenCallback?.onCustomViewHidden()
        customFullscreenCallback = null
    }

    private fun hideKeyboard(v: View) {
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        imm.hideSoftInputFromWindow(v.windowToken, 0)
    }

    // ===== DIALOGS (ABAS, ESCUDO, MENU, SENHAS, DOWNLOADS, CONFIGURAÇÕES) =====

    private fun showTabSwitcherDialog() {
        val labels = tabs.map { tab ->
            val prefix = if (tab.isIncognito) "[Incognito] " else ""
            val active = if (tab.id == activeTabId) "● " else ""
            "$active$prefix${tab.title.take(36)}"
        }.toTypedArray()

        AlertDialog.Builder(this)
            .setTitle("${t("tabs_title")} (${tabs.size})")
            .setItems(labels) { _, which -> switchTab(tabs[which].id) }
            .setPositiveButton("+ ${t("new_tab")}") { _, _ -> createTab(null, incognito = false, switchTo = true) }
            .setNeutralButton("+ ${t("incognito")}") { _, _ -> createTab(null, incognito = true, switchTo = true) }
            .setNegativeButton(t("close")) { _, _ -> activeTab()?.let { closeTab(it.id) } }
            .show()
    }

    private fun showShieldDialog() {
        val cur = activeTab() ?: return
        val dom = if (!cur.isInternal) Security.extractDomain(cur.url) else ""
        val isDark = dom.isNotEmpty() && storage.darkSites.contains(dom)
        val items = mutableListOf<String>()
        items.add("${t("adblock_global")}: ${if (adblock.isEnabled()) "ON" else "OFF"}")
        if (dom.isNotEmpty()) {
            items.add("${t("adblock_site")} ($dom): ${if (!adblock.isSiteAllowed(dom)) "ON" else "OFF"}")
            items.add("${t("dark_site")}: ${if (isDark) "ON" else "OFF"}")
            items.add("${t("desktop_site")}: ${if (cur.desktopMode) "ON" else "OFF"}")
            items.add(t("translate_page"))
            items.add(t("restore_orig"))
        }
        items.add("${t("update_lists")} (${adblock.rulesCount()})")

        AlertDialog.Builder(this)
            .setTitle("${t("shield_title")} · ${adblock.tabCount(cur.id)}")
            .setItems(items.toTypedArray()) { _, which ->
                var idx = 0
                if (which == idx++) {
                    val next = !adblock.isEnabled()
                    adblock.setEnabled(next)
                    storage.settings.adblockEnabled = next
                    storage.save()
                    updateChrome()
                    return@setItems
                }
                if (dom.isNotEmpty()) {
                    if (which == idx++) {
                        adblock.setSiteAllowed(dom, !adblock.isSiteAllowed(dom))
                        storage.allowedSites.clear()
                        storage.allowedSites.addAll(adblock.allowedSitesList())
                        storage.save()
                        cur.webView.reload()
                        return@setItems
                    }
                    if (which == idx++) {
                        val nowDark = if (storage.darkSites.contains(dom)) {
                            storage.darkSites.remove(dom); false
                        } else {
                            storage.darkSites.add(dom); true
                        }
                        storage.save()
                        cur.webView.evaluateJavascript(AdBlockEngine.siteDarkModeScript(nowDark), null)
                        return@setItems
                    }
                    if (which == idx++) {
                        cur.desktopMode = !cur.desktopMode
                        cur.webView.settings.userAgentString =
                            Security.sanitizeMobileUserAgent(WebSettings.getDefaultUserAgent(this), cur.desktopMode)
                        cur.webView.reload()
                        return@setItems
                    }
                    if (which == idx++) {
                        showTranslatePicker(cur)
                        return@setItems
                    }
                    if (which == idx++) {
                        cur.webView.evaluateJavascript(AdBlockEngine.translateRestoreScript(), null)
                        return@setItems
                    }
                }
                if (which == idx) {
                    Toast.makeText(this, "${t("update_lists")}...", Toast.LENGTH_SHORT).show()
                    executor.execute {
                        val fetched = NetworkHelpers.fetchRemoteAdblockDomains()
                        val total = adblock.mergeRemoteDomains(fetched)
                        runOnUiThread {
                            Toast.makeText(this, "$total filtros ativos", Toast.LENGTH_SHORT).show()
                        }
                    }
                }
            }
            .show()
    }

    private fun showTranslatePicker(tab: MobileTab) {
        val langs = listOf(
            "pt" to "Português", "en" to "English", "es" to "Español",
            "fr" to "Français", "de" to "Deutsch", "it" to "Italiano",
            "ja" to "日本語", "ko" to "한국어", "zh-CN" to "中文", "ru" to "Русский"
        )
        AlertDialog.Builder(this)
            .setTitle(t("translate_page"))
            .setItems(langs.map { it.second }.toTypedArray()) { _, which ->
                val target = langs[which].first
                storage.settings.translateTargetLang = target
                storage.save()
                translateAuthorizedUntil = System.currentTimeMillis() + 15_000L
                tab.webView.evaluateJavascript(AdBlockEngine.translateCollectScript(target), null)
            }
            .show()
    }

    private fun showMainMenuDialog() {
        val cur = activeTab() ?: return
        val actions = arrayOf(
            t("bookmark_add"),
            t("bookmarks"),
            t("history"),
            t("downloads"),
            t("passwords"),
            t("notes"),
            t("find_in_page"),
            t("share"),
            t("clear_data"),
            t("settings")
        )
        AlertDialog.Builder(this)
            .setTitle("Aegis Browser")
            .setItems(actions) { _, which ->
                when (which) {
                    0 -> if (!cur.isInternal) {
                        val added = storage.toggleBookmark(cur.url, cur.title)
                        Toast.makeText(this, if (added) "★ ${t("bookmarks")}" else t("delete"), Toast.LENGTH_SHORT).show()
                    }
                    1 -> showBookmarksDialog()
                    2 -> showHistoryDialog()
                    3 -> showDownloadsDialog()
                    4 -> showPasswordsDialog()
                    5 -> showNotesDialog()
                    6 -> {
                        findBar.visibility = View.VISIBLE
                        findInput.requestFocus()
                    }
                    7 -> if (!cur.isInternal) {
                        val share = Intent(Intent.ACTION_SEND).apply {
                            type = "text/plain"
                            putExtra(Intent.EXTRA_TEXT, cur.url)
                        }
                        startActivity(Intent.createChooser(share, t("share")))
                    }
                    8 -> showClearDataDialog()
                    9 -> showSettingsDialog()
                }
            }
            .show()
    }

    private fun showBookmarksDialog() {
        if (storage.bookmarks.isEmpty()) {
            Toast.makeText(this, t("empty"), Toast.LENGTH_SHORT).show()
            return
        }
        val names = storage.bookmarks.map { "${it.title}\n${it.url}" }.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle(t("bookmarks"))
            .setItems(names) { _, which ->
                activeTab()?.let { navigateTab(it, storage.bookmarks[which].url) }
            }
            .setNegativeButton(t("close"), null)
            .show()
    }

    private fun showHistoryDialog() {
        if (storage.history.isEmpty()) {
            Toast.makeText(this, t("empty"), Toast.LENGTH_SHORT).show()
            return
        }
        val slice = storage.history.take(50)
        val names = slice.map { "${it.title}\n${it.visitedAt}" }.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle(t("history"))
            .setItems(names) { _, which ->
                activeTab()?.let { navigateTab(it, slice[which].url) }
            }
            .setNeutralButton(t("clear")) { _, _ ->
                storage.history.clear()
                storage.save()
                Toast.makeText(this, t("clear"), Toast.LENGTH_SHORT).show()
            }
            .setNegativeButton(t("close"), null)
            .show()
    }

    private fun showDownloadsDialog() {
        if (storage.downloads.isEmpty()) {
            Toast.makeText(this, t("empty"), Toast.LENGTH_SHORT).show()
            return
        }
        val items = storage.downloads.take(30)
        val labels = items.map { d ->
            val tag = if (d.status == "blocked_risk") "[!] " else ""
            "$tag${d.filename}\n${d.createdAt}${if (d.riskReason != null) " · ${d.riskReason}" else ""}"
        }.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle(t("downloads"))
            .setItems(labels) { _, which ->
                val d = items[which]
                if (d.status == "blocked_risk") {
                    AlertDialog.Builder(this)
                        .setTitle(t("risk_title"))
                        .setMessage("${d.filename}\n\n${d.riskReason ?: ""}")
                        .setNegativeButton(t("cancel"), null)
                        .setPositiveButton(t("download_anyway")) { _, _ ->
                            d.status = "completed"
                            storage.save()
                            enqueueSystemDownload(d.url, d.filename, WebSettings.getDefaultUserAgent(this), "*/*")
                        }
                        .show()
                }
            }
            .setNeutralButton(t("clear")) { _, _ ->
                storage.downloads.clear()
                storage.save()
            }
            .setNegativeButton(t("close"), null)
            .show()
    }

    private fun showPasswordsDialog() {
        val cur = activeTab()
        val curDom = if (cur != null && !cur.isInternal) Security.extractDomain(cur.url) else ""
        val list = storage.passwords
        val labels = list.map { "${it.domain} · ${it.username}" }.toTypedArray()

        AlertDialog.Builder(this)
            .setTitle("${t("passwords")} (AES-256-GCM)")
            .setItems(labels) { _, which ->
                val entry = list[which]
                val plain = Security.decryptSecret(entry.passwordEnc)
                AlertDialog.Builder(this)
                    .setTitle(entry.domain)
                    .setMessage(entry.username)
                    .setPositiveButton(t("fill")) { _, _ ->
                        if (cur != null && !cur.isInternal) {
                            cur.webView.evaluateJavascript(AdBlockEngine.passwordFillScript(entry.username, plain), null)
                        }
                    }
                    .setNeutralButton(t("copy")) { _, _ ->
                        val cb = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        cb.setPrimaryClip(ClipData.newPlainText("password", plain))
                        Toast.makeText(this, t("copy"), Toast.LENGTH_SHORT).show()
                    }
                    .setNegativeButton(t("delete")) { _, _ ->
                        storage.passwords.removeAll { it.id == entry.id }
                        storage.save()
                    }
                    .show()
            }
            .setPositiveButton("+ ${t("add_password")}") { _, _ -> showAddPasswordDialog(curDom) }
            .setNegativeButton(t("close"), null)
            .show()
    }

    private fun showAddPasswordDialog(defaultDomain: String) {
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 24, 48, 12)
        }
        val domIn = EditText(this).apply { hint = "github.com"; setText(defaultDomain) }
        val userIn = EditText(this).apply { hint = "user@email.com" }
        val passIn = EditText(this).apply {
            hint = "••••••••"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
        }
        layout.addView(domIn); layout.addView(userIn); layout.addView(passIn)

        AlertDialog.Builder(this)
            .setTitle(t("add_password"))
            .setView(layout)
            .setPositiveButton(t("save")) { _, _ ->
                storage.savePassword(domIn.text.toString(), "https://${domIn.text}", userIn.text.toString(), passIn.text.toString())
                Toast.makeText(this, t("save"), Toast.LENGTH_SHORT).show()
            }
            .setNegativeButton(t("cancel"), null)
            .show()
    }

    private fun showNotesDialog() {
        val input = EditText(this).apply {
            setText(storage.notes)
            minLines = 6
        }
        AlertDialog.Builder(this)
            .setTitle(t("notes"))
            .setView(input)
            .setPositiveButton(t("save")) { _, _ ->
                storage.notes = input.text.toString()
                storage.save()
            }
            .setNegativeButton(t("cancel"), null)
            .show()
    }

    private fun showClearDataDialog() {
        AlertDialog.Builder(this)
            .setTitle(t("clear_data"))
            .setPositiveButton(t("clear")) { _, _ ->
                storage.history.clear()
                storage.save()
                CookieManager.getInstance().removeAllCookies(null)
                CookieManager.getInstance().flush()
                tabs.forEach { it.webView.clearCache(true) }
                Toast.makeText(this, t("clear"), Toast.LENGTH_SHORT).show()
            }
            .setNegativeButton(t("cancel"), null)
            .show()
    }

    private fun showSettingsDialog() {
        val s = storage.settings
        val langLabel = I18n.languages.find { it.first == s.uiLanguage }?.second ?: s.uiLanguage
        val items = arrayOf(
            "${t("language")}: $langLabel",
            "${t("search_engine")}: ${s.searchEngine}",
            "${t("cookie_banners")}: ${if (s.blockCookieBanners) "ON" else "OFF"}",
            "${t("strip_trackers")}: ${if (s.stripTrackingParams) "ON" else "OFF"}",
            "${t("sponsorblock")}: ${if (s.sponsorblockEnabled) "ON" else "OFF"}"
        )
        AlertDialog.Builder(this)
            .setTitle(t("settings"))
            .setItems(items) { _, which ->
                when (which) {
                    0 -> {
                        val names = I18n.languages.map { it.second }.toTypedArray()
                        AlertDialog.Builder(this)
                            .setTitle(t("language"))
                            .setItems(names) { _, lIdx ->
                                s.uiLanguage = I18n.languages[lIdx].first
                                storage.save()
                                applyLanguageToChrome()
                                activeTab()?.let { if (it.isInternal && it.url == "aegis://newtab") renderNewTab(it) }
                            }
                            .show()
                    }
                    1 -> {
                        val engines = arrayOf("google", "duckduckgo", "brave")
                        AlertDialog.Builder(this)
                            .setTitle(t("search_engine"))
                            .setItems(engines) { _, eIdx ->
                                s.searchEngine = engines[eIdx]
                                storage.save()
                            }
                            .show()
                    }
                    2 -> { s.blockCookieBanners = !s.blockCookieBanners; storage.save() }
                    3 -> { s.stripTrackingParams = !s.stripTrackingParams; storage.save() }
                    4 -> { s.sponsorblockEnabled = !s.sponsorblockEnabled; storage.save() }
                }
            }
            .setNegativeButton(t("close"), null)
            .show()
    }

    inner class AegisJsBridge(private val tab: MobileTab) {
        @JavascriptInterface
        fun navigate(input: String) {
            runOnUiThread {
                if (tab.isInternal) navigateTab(tab, input)
            }
        }

        @JavascriptInterface
        fun goHome() {
            runOnUiThread {
                if (tab.isInternal) renderNewTab(tab)
            }
        }

        @JavascriptInterface
        fun proceedBlocked(url: String) {
            runOnUiThread {
                if (!tab.isInternal || Security.isDangerousScheme(url)) return@runOnUiThread
                val dom = Security.extractDomain(url)
                if (dom.isNotEmpty()) bypassedDomains.add(dom)
                navigateTab(tab, url)
            }
        }

        @JavascriptInterface
        fun onTranslatePayload(targetLang: String, jsonItems: String) {
            if (System.currentTimeMillis() > translateAuthorizedUntil) return
            translateAuthorizedUntil = 0L
            executor.execute {
                try {
                    val arr = JSONArray(jsonItems)
                    val items = mutableListOf<Pair<Int, String>>()
                    for (i in 0 until arr.length()) {
                        val pair = arr.getJSONArray(i)
                        items.add(pair.getInt(0) to pair.getString(1))
                    }
                    val translated = NetworkHelpers.translateTexts(items, targetLang)
                    val outArr = JSONArray()
                    for ((idx, txt) in translated) {
                        outArr.put(JSONArray().put(idx).put(txt))
                    }
                    val js = """
                        (function(){
                          var pairs=$outArr;
                          var nodes=window.__aegisOrigNodes;
                          if(!Array.isArray(nodes)) return;
                          for(var i=0;i<pairs.length;i++){
                            var entry=nodes[pairs[i][0]];
                            if(entry&&entry.node&&entry.node.parentNode) entry.node.nodeValue=pairs[i][1];
                          }
                          window.__aegisTranslated=true;
                        })();
                    """.trimIndent()
                    runOnUiThread { tab.webView.evaluateJavascript(js, null) }
                } catch (_: Exception) {
                }
            }
        }
    }
}
