package com.aegis.browser.core

import android.net.Uri
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.net.URLEncoder
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

object Security {
    private const val KEYSTORE_ALIAS = "aegis_browser_vault_aes256_gcm"

    private val dangerousSchemes = listOf(
        "javascript:", "vbscript:", "data:", "file:", "content:", "blob:", "about:srcdoc", "view-source:"
    )

    private val dangerousDownloadExts = listOf(
        ".apk", ".apks", ".xapk", ".dex", ".jar", ".sh", ".run", ".bin", ".elf",
        ".exe", ".msi", ".bat", ".cmd", ".ps1", ".vbs", ".js", ".scr", ".hta"
    )

    private val trackingKeys = setOf(
        "fbclid", "gclid", "dclid", "msclkid", "mc_cid", "mc_eid",
        "yclid", "igshid", "si", "ref_src", "ref_url", "_hsenc", "_hsmi", "mkt_tok", "spm"
    )

    fun isDangerousScheme(raw: String): Boolean {
        val low = raw.trim().lowercase()
        return dangerousSchemes.any { low.startsWith(it) }
    }

    fun isDangerousDownloadExt(filename: String): Boolean {
        val low = filename.trim().lowercase()
        return dangerousDownloadExts.any { low.endsWith(it) }
    }

    fun resolveOmniboxInput(raw: String, searchEngine: String): String {
        val trimmed = raw.trim()
        if (trimmed.isEmpty()) return "aegis://newtab"
        if (trimmed.startsWith("aegis://")) return trimmed
        if (isDangerousScheme(trimmed)) return "aegis://newtab"
        if (trimmed.startsWith("http://") || trimmed.startsWith("https://")) return trimmed

        val looksLikeHost = !trimmed.contains(' ') &&
            (trimmed.startsWith("localhost") ||
                trimmed.startsWith("127.0.0.1") ||
                (trimmed.contains('.') && !trimmed.startsWith('.') && !trimmed.endsWith('.')))

        if (looksLikeHost) {
            val scheme = if (trimmed.startsWith("localhost") || trimmed.startsWith("127.0.0.1")) "http" else "https"
            return "$scheme://$trimmed"
        }

        val encoded = URLEncoder.encode(trimmed, "UTF-8")
        return when (searchEngine) {
            "duckduckgo" -> "https://duckduckgo.com/?q=$encoded"
            "brave" -> "https://search.brave.com/search?q=$encoded"
            else -> "https://www.google.com/search?q=$encoded"
        }
    }

    fun stripTrackingParams(rawUrl: String): String {
        if (!rawUrl.contains('?')) return rawUrl
        return try {
            val uri = Uri.parse(rawUrl)
            val names = uri.queryParameterNames
            if (names.isEmpty()) return rawUrl
            var removedAny = false
            val builder = uri.buildUpon().clearQuery()
            for (name in names) {
                val low = name.lowercase()
                if (low.startsWith("utm_") || trackingKeys.contains(low)) {
                    removedAny = true
                } else {
                    for (v in uri.getQueryParameters(name)) {
                        builder.appendQueryParameter(name, v)
                    }
                }
            }
            if (removedAny) builder.build().toString() else rawUrl
        } catch (_: Exception) {
            rawUrl
        }
    }

    fun extractDomain(rawUrl: String): String {
        return try {
            val host = Uri.parse(rawUrl).host ?: return ""
            host.lowercase().removePrefix("www.")
        } catch (_: Exception) {
            ""
        }
    }

    fun sanitizeMobileUserAgent(defaultUa: String, desktopMode: Boolean): String {
        if (desktopMode) {
            return "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Aegis/1.4.0"
        }
        val cleaned = defaultUa
            .replace("; wv", "")
            .replace(Regex("\\s+EdgA?/[\\d.]+", RegexOption.IGNORE_CASE), "")
            .replace(Regex("\\s+Aegis/[\\d.]+", RegexOption.IGNORE_CASE), "")
            .trim()
        return "$cleaned Aegis/1.4.0"
    }

    private fun getOrCreateKey(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val existing = ks.getKey(KEYSTORE_ALIAS, null) as? SecretKey
        if (existing != null) return existing
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        val spec = KeyGenParameterSpec.Builder(
            KEYSTORE_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        gen.init(spec)
        return gen.generateKey()
    }

    fun encryptSecret(plain: String): String {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
        val iv = cipher.iv
        val enc = cipher.doFinal(plain.toByteArray(Charsets.UTF_8))
        val combined = ByteArray(iv.size + enc.size)
        System.arraycopy(iv, 0, combined, 0, iv.size)
        System.arraycopy(enc, 0, combined, iv.size, enc.size)
        return Base64.encodeToString(combined, Base64.NO_WRAP)
    }

    fun decryptSecret(encoded: String): String {
        return try {
            val combined = Base64.decode(encoded, Base64.NO_WRAP)
            if (combined.size < 13) return ""
            val iv = combined.copyOfRange(0, 12)
            val data = combined.copyOfRange(12, combined.size)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), GCMParameterSpec(128, iv))
            String(cipher.doFinal(data), Charsets.UTF_8)
        } catch (_: Exception) {
            ""
        }
    }
}
