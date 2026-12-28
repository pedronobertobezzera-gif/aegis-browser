package com.aegis.browser

import com.aegis.browser.core.AdBlockEngine
import com.aegis.browser.core.I18n
import com.aegis.browser.core.Security
import org.junit.Assert.*
import org.junit.Test

class SecurityAndAdBlockTest {
    @Test
    fun blocksDangerousSchemes() {
        assertTrue(Security.isDangerousScheme("javascript:alert(1)"))
        assertTrue(Security.isDangerousScheme("file:///etc/passwd"))
        assertTrue(Security.isDangerousScheme("data:text/html,<script>alert(1)</script>"))
        assertFalse(Security.isDangerousScheme("https://github.com"))
    }

    @Test
    fun detectsDangerousDownloadExtensions() {
        assertTrue(Security.isDangerousDownloadExt("app-release.apk"))
        assertTrue(Security.isDangerousDownloadExt("script.sh"))
        assertTrue(Security.isDangerousDownloadExt("setup.exe"))
        assertFalse(Security.isDangerousDownloadExt("document.pdf"))
        assertFalse(Security.isDangerousDownloadExt("photo.png"))
    }

    @Test
    fun sanitizesUserAgentToAegis() {
        val ua = Security.sanitizeMobileUserAgent(
            "Mozilla/5.0 (Linux; Android 14; Pixel 8; wv) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36",
            desktopMode = false
        )
        assertFalse(ua.contains("; wv"))
        assertTrue(ua.endsWith("Aegis/1.4.0"))
    }

    @Test
    fun adblockBlocksHostsAndRespectsAllowlist() {
        val ab = AdBlockEngine(true, 0L, listOf("allowed.com"), listOf("ads.custom.test"))
        assertTrue(ab.shouldBlockHost("doubleclick.net"))
        assertTrue(ab.shouldBlockHost("sub.doubleclick.net"))
        assertTrue(ab.shouldBlockHost("ads.custom.test"))
        assertFalse(ab.shouldBlockHost("github.com"))
        assertTrue(ab.isSiteAllowed("allowed.com"))
    }

    @Test
    fun allSixLanguagesHaveCoreKeys() {
        val keys = listOf("omnibox_ph", "blocked_proceed", "download_anyway", "settings", "language")
        for ((code, _) in I18n.languages) {
            for (k in keys) {
                assertNotEquals("Missing $k for $code", k, I18n.t(code, k))
            }
        }
    }
}
