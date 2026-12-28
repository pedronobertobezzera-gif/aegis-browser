package com.aegis.browser.model

data class BrowserSettings(
    var searchEngine: String = "google",
    var uiLanguage: String = "pt-BR",
    var translateTargetLang: String = "pt",
    var adblockEnabled: Boolean = true,
    var cosmeticFiltering: Boolean = true,
    var blockCookieBanners: Boolean = true,
    var stripTrackingParams: Boolean = true,
    var sponsorblockEnabled: Boolean = true,
    var desktopModeDefault: Boolean = false
)

data class BookmarkItem(
    val url: String,
    val title: String,
    val createdAt: String
)

data class HistoryItem(
    val id: String,
    val url: String,
    val title: String,
    val visitedAt: String
)

data class TopSiteItem(
    val url: String,
    val title: String,
    val domain: String,
    var visits: Int = 1
)

data class PasswordEntry(
    val id: String,
    val domain: String,
    val url: String,
    val username: String,
    val passwordEnc: String,
    val updatedAt: String
)

data class DownloadRecord(
    val id: String,
    val url: String,
    val filename: String,
    var status: String, // "completed", "downloading", "blocked_risk"
    val riskReason: String? = null,
    val createdAt: String
)
