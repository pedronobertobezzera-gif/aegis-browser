package com.aegis.browser.core

import android.content.Context
import com.aegis.browser.model.*
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.UUID

class Storage(context: Context) {
    private val file = File(context.filesDir, "aegis_android_data.json")
    private val fmt = SimpleDateFormat("dd/MM/yyyy HH:mm", Locale.getDefault())

    var settings = BrowserSettings()
    val bookmarks = mutableListOf<BookmarkItem>()
    val history = mutableListOf<HistoryItem>()
    val topSites = mutableListOf<TopSiteItem>()
    val passwords = mutableListOf<PasswordEntry>()
    val downloads = mutableListOf<DownloadRecord>()
    val darkSites = mutableSetOf<String>()
    val allowedSites = mutableListOf<String>()
    val customAdDomains = mutableListOf<String>()
    var adblockTotal: Long = 0
    var notes: String = ""

    init {
        load()
    }

    private fun nowStr(): String = fmt.format(Date())

    @Synchronized
    fun load() {
        if (!file.exists()) {
            seedDefaults()
            save()
            return
        }
        try {
            val root = JSONObject(file.readText(Charsets.UTF_8))
            root.optJSONObject("settings")?.let { s ->
                settings = BrowserSettings(
                    searchEngine = s.optString("searchEngine", "google"),
                    uiLanguage = s.optString("uiLanguage", "pt-BR"),
                    translateTargetLang = s.optString("translateTargetLang", "pt"),
                    adblockEnabled = s.optBoolean("adblockEnabled", true),
                    cosmeticFiltering = s.optBoolean("cosmeticFiltering", true),
                    blockCookieBanners = s.optBoolean("blockCookieBanners", true),
                    stripTrackingParams = s.optBoolean("stripTrackingParams", true),
                    sponsorblockEnabled = s.optBoolean("sponsorblockEnabled", true),
                    desktopModeDefault = s.optBoolean("desktopModeDefault", false)
                )
            }
            adblockTotal = root.optLong("adblockTotal", 0L)
            notes = root.optString("notes", "")

            bookmarks.clear()
            root.optJSONArray("bookmarks")?.let { arr ->
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    bookmarks.add(BookmarkItem(o.getString("url"), o.getString("title"), o.optString("createdAt")))
                }
            }
            history.clear()
            root.optJSONArray("history")?.let { arr ->
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    history.add(HistoryItem(o.getString("id"), o.getString("url"), o.getString("title"), o.optString("visitedAt")))
                }
            }
            topSites.clear()
            root.optJSONArray("topSites")?.let { arr ->
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    topSites.add(TopSiteItem(o.getString("url"), o.getString("title"), o.getString("domain"), o.optInt("visits", 1)))
                }
            }
            passwords.clear()
            root.optJSONArray("passwords")?.let { arr ->
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    passwords.add(
                        PasswordEntry(
                            o.getString("id"),
                            o.getString("domain"),
                            o.optString("url"),
                            o.getString("username"),
                            o.getString("passwordEnc"),
                            o.optString("updatedAt")
                        )
                    )
                }
            }
            downloads.clear()
            root.optJSONArray("downloads")?.let { arr ->
                for (i in 0 until arr.length()) {
                    val o = arr.getJSONObject(i)
                    downloads.add(
                        DownloadRecord(
                            o.getString("id"),
                            o.getString("url"),
                            o.getString("filename"),
                            o.getString("status"),
                            o.optString("riskReason").ifEmpty { null },
                            o.optString("createdAt")
                        )
                    )
                }
            }
            darkSites.clear()
            root.optJSONArray("darkSites")?.let { arr ->
                for (i in 0 until arr.length()) darkSites.add(arr.getString(i))
            }
            allowedSites.clear()
            root.optJSONArray("allowedSites")?.let { arr ->
                for (i in 0 until arr.length()) allowedSites.add(arr.getString(i))
            }
            customAdDomains.clear()
            root.optJSONArray("customAdDomains")?.let { arr ->
                for (i in 0 until arr.length()) customAdDomains.add(arr.getString(i))
            }
        } catch (_: Exception) {
            seedDefaults()
        }
    }

    private fun seedDefaults() {
        bookmarks.clear()
        bookmarks.add(BookmarkItem("https://www.google.com", "Google", nowStr()))
        bookmarks.add(BookmarkItem("https://m.youtube.com", "YouTube", nowStr()))
        bookmarks.add(BookmarkItem("https://github.com", "GitHub", nowStr()))
        topSites.clear()
        topSites.add(TopSiteItem("https://m.youtube.com", "YouTube", "youtube.com", 5))
        topSites.add(TopSiteItem("https://github.com", "GitHub", "github.com", 4))
        topSites.add(TopSiteItem("https://www.reddit.com", "Reddit", "reddit.com", 3))
        topSites.add(TopSiteItem("https://duckduckgo.com", "DuckDuckGo", "duckduckgo.com", 2))
    }

    @Synchronized
    fun save() {
        try {
            val root = JSONObject()
            root.put("settings", JSONObject().apply {
                put("searchEngine", settings.searchEngine)
                put("uiLanguage", settings.uiLanguage)
                put("translateTargetLang", settings.translateTargetLang)
                put("adblockEnabled", settings.adblockEnabled)
                put("cosmeticFiltering", settings.cosmeticFiltering)
                put("blockCookieBanners", settings.blockCookieBanners)
                put("stripTrackingParams", settings.stripTrackingParams)
                put("sponsorblockEnabled", settings.sponsorblockEnabled)
                put("desktopModeDefault", settings.desktopModeDefault)
            })
            root.put("adblockTotal", adblockTotal)
            root.put("notes", notes)
            root.put("bookmarks", JSONArray().apply {
                bookmarks.forEach {
                    put(JSONObject().put("url", it.url).put("title", it.title).put("createdAt", it.createdAt))
                }
            })
            root.put("history", JSONArray().apply {
                history.take(400).forEach {
                    put(JSONObject().put("id", it.id).put("url", it.url).put("title", it.title).put("visitedAt", it.visitedAt))
                }
            })
            root.put("topSites", JSONArray().apply {
                topSites.take(12).forEach {
                    put(JSONObject().put("url", it.url).put("title", it.title).put("domain", it.domain).put("visits", it.visits))
                }
            })
            root.put("passwords", JSONArray().apply {
                passwords.forEach {
                    put(
                        JSONObject()
                            .put("id", it.id)
                            .put("domain", it.domain)
                            .put("url", it.url)
                            .put("username", it.username)
                            .put("passwordEnc", it.passwordEnc)
                            .put("updatedAt", it.updatedAt)
                    )
                }
            })
            root.put("downloads", JSONArray().apply {
                downloads.take(100).forEach {
                    put(
                        JSONObject()
                            .put("id", it.id)
                            .put("url", it.url)
                            .put("filename", it.filename)
                            .put("status", it.status)
                            .put("riskReason", it.riskReason ?: "")
                            .put("createdAt", it.createdAt)
                    )
                }
            })
            root.put("darkSites", JSONArray(darkSites.toList()))
            root.put("allowedSites", JSONArray(allowedSites))
            root.put("customAdDomains", JSONArray(customAdDomains))
            file.writeText(root.toString(), Charsets.UTF_8)
        } catch (_: Exception) {
        }
    }

    fun recordVisit(url: String, title: String) {
        if (!url.startsWith("http://") && !url.startsWith("https://")) return
        val cleanTitle = title.ifBlank { Security.extractDomain(url).ifBlank { url } }
        history.add(0, HistoryItem(UUID.randomUUID().toString(), url, cleanTitle, nowStr()))
        if (history.size > 400) history.subList(400, history.size).clear()

        val dom = Security.extractDomain(url)
        if (dom.isNotEmpty()) {
            val existing = topSites.find { it.domain == dom }
            if (existing != null) {
                existing.visits += 1
            } else {
                topSites.add(TopSiteItem("https://$dom", cleanTitle.take(20), dom, 1))
            }
            topSites.sortByDescending { it.visits }
            if (topSites.size > 12) topSites.subList(12, topSites.size).clear()
        }
        save()
    }

    fun toggleBookmark(url: String, title: String): Boolean {
        val idx = bookmarks.indexOfFirst { it.url == url }
        return if (idx >= 0) {
            bookmarks.removeAt(idx)
            save()
            false
        } else {
            bookmarks.add(0, BookmarkItem(url, title.ifBlank { url }, nowStr()))
            save()
            true
        }
    }

    fun savePassword(domain: String, url: String, username: String, plainPass: String) {
        val cleanDom = domain.trim().lowercase().removePrefix("www.")
        val cleanUser = username.trim()
        if (cleanDom.isEmpty() || cleanUser.isEmpty() || plainPass.isEmpty()) return
        val enc = Security.encryptSecret(plainPass)
        passwords.removeAll { it.domain == cleanDom && it.username.equals(cleanUser, ignoreCase = true) }
        passwords.add(0, PasswordEntry(UUID.randomUUID().toString(), cleanDom, url, cleanUser, enc, nowStr()))
        save()
    }

    fun addDownload(url: String, filename: String, status: String, riskReason: String? = null): DownloadRecord {
        val rec = DownloadRecord(UUID.randomUUID().toString(), url, filename, status, riskReason, nowStr())
        downloads.add(0, rec)
        if (downloads.size > 100) downloads.subList(100, downloads.size).clear()
        save()
        return rec
    }
}
