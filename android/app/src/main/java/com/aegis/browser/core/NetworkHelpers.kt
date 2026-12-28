package com.aegis.browser.core

import org.json.JSONArray
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

object NetworkHelpers {
    fun fetchSponsorBlockSegments(videoId: String): List<Pair<Double, Double>> {
        return try {
            val url = URL("https://sponsor.ajay.app/api/skipSegments?videoID=$videoId&categories=[\"sponsor\",\"selfpromo\",\"interaction\"]")
            val conn = (url.openConnection() as HttpURLConnection).apply {
                connectTimeout = 5000
                readTimeout = 5000
                setRequestProperty("User-Agent", "AegisBrowser/1.4")
            }
            if (conn.responseCode != 200) return emptyList()
            val body = conn.inputStream.bufferedReader().use { it.readText() }
            val arr = JSONArray(body)
            val out = mutableListOf<Pair<Double, Double>>()
            for (i in 0 until arr.length()) {
                val seg = arr.getJSONObject(i).optJSONArray("segment") ?: continue
                if (seg.length() >= 2) {
                    val s = seg.getDouble(0)
                    val e = seg.getDouble(1)
                    if (e > s + 0.5) out.add(s to e)
                }
            }
            out
        } catch (_: Exception) {
            emptyList()
        }
    }

    fun translateTexts(items: List<Pair<Int, String>>, targetLang: String): List<Pair<Int, String>> {
        if (items.isEmpty()) return emptyList()
        val sep = "\nAEGIS_SEP_99\n"
        val out = mutableListOf<Pair<Int, String>>()
        val chunk = mutableListOf<Pair<Int, String>>()
        var charLen = 0

        fun flushChunk() {
            if (chunk.isEmpty()) return
            try {
                val joined = chunk.joinToString(sep) { it.second }
                val q = URLEncoder.encode(joined, "UTF-8")
                val tl = URLEncoder.encode(targetLang, "UTF-8")
                val url = URL("https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl=$tl&dt=t&q=$q")
                val conn = (url.openConnection() as HttpURLConnection).apply {
                    connectTimeout = 8000
                    readTimeout = 8000
                    setRequestProperty("User-Agent", "Mozilla/5.0 (Linux; Android 14)")
                }
                if (conn.responseCode == 200) {
                    val body = conn.inputStream.bufferedReader().use { it.readText() }
                    val root = JSONArray(body)
                    val parts = root.optJSONArray(0)
                    val full = StringBuilder()
                    if (parts != null) {
                        for (i in 0 until parts.length()) {
                            full.append(parts.optJSONArray(i)?.optString(0) ?: "")
                        }
                    }
                    val translated = full.toString().split(Regex("\\s*AEGIS_SEP_99\\s*"))
                    for (i in chunk.indices) {
                        val tr = translated.getOrNull(i)?.trim()
                        if (!tr.isNullOrEmpty()) out.add(chunk[i].first to tr)
                    }
                }
            } catch (_: Exception) {
            }
            chunk.clear()
            charLen = 0
        }

        for (pair in items) {
            if (charLen + pair.second.length > 2200) flushChunk()
            chunk.add(pair)
            charLen += pair.second.length + sep.length
        }
        flushChunk()
        return out
    }

    fun fetchRemoteAdblockDomains(): Set<String> {
        val out = HashSet<String>(16384)
        val urls = listOf(
            "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext"
        )
        for (u in urls) {
            try {
                val conn = (URL(u).openConnection() as HttpURLConnection).apply {
                    connectTimeout = 10000
                    readTimeout = 10000
                    setRequestProperty("User-Agent", "AegisBrowser/1.4")
                }
                if (conn.responseCode == 200) {
                    BufferedReader(InputStreamReader(conn.inputStream)).useLines { lines ->
                        lines.forEach { raw ->
                            val line = raw.trim()
                            if (line.isEmpty() || line.startsWith("#")) return@forEach
                            val parts = line.split(Regex("\\s+"))
                            val host = if (parts.size >= 2) parts[1] else parts[0]
                            val clean = host.lowercase().removePrefix("www.")
                            if (clean.contains('.') && clean != "localhost" && !clean.startsWith("0.0.0.0")) {
                                out.add(clean)
                            }
                        }
                    }
                }
            } catch (_: Exception) {
            }
        }
        return out
    }
}
