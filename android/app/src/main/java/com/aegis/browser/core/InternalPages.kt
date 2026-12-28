package com.aegis.browser.core

import com.aegis.browser.model.TopSiteItem

object InternalPages {
    private fun esc(s: String): String = s
        .replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")

    fun newTabHtml(
        logoUri: String,
        lang: String,
        isIncognito: Boolean,
        totalBlocked: Long,
        rulesCount: Int,
        topSites: List<TopSiteItem>
    ): String {
        val bg = if (isIncognito) "#14111C" else "#100F0F"
        val title = if (isIncognito) I18n.t(lang, "incognito") else "Aegis Browser"
        val sub = if (isIncognito) I18n.t(lang, "incognito_desc") else "$rulesCount filtros · $totalBlocked ${I18n.t(lang, "ads_blocked").lowercase()}"
        val sitesHtml = topSites.take(8).joinToString("") { s ->
            val letter = esc((s.title.firstOrNull() ?: '?').uppercaseChar().toString())
            """
            <a class="site" href="${esc(s.url)}">
              <div class="site-ic">$letter</div>
              <div class="site-nm">${esc(s.title)}</div>
            </a>
            """.trimIndent()
        }
        return """
        <!DOCTYPE html>
        <html>
        <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1" />
        <style>
          *{box-sizing:border-box;margin:0;padding:0;font-family:system-ui,-apple-system,sans-serif;}
          body{background:$bg;color:#EDEDED;padding:34px 18px 28px;min-height:100vh;}
          .head{display:flex;flex-direction:column;align-items:center;text-align:center;gap:10px;margin-bottom:26px;}
          .logo{width:64px;height:64px;border-radius:16px;}
          h1{font-size:22px;font-weight:600;letter-spacing:-0.02em;}
          .sub{font-size:12.5px;color:#9A9A9A;}
          .search{display:flex;gap:8px;margin-bottom:24px;}
          .search input{flex:1;height:44px;border-radius:12px;border:1px solid #2C2C2C;background:#171717;color:#EDEDED;padding:0 14px;font-size:14px;outline:none;}
          .search button{height:44px;padding:0 16px;border-radius:12px;border:none;background:#34B37E;color:#09130E;font-weight:600;font-size:14px;}
          .stat{background:#171717;border:1px solid #262626;border-radius:12px;padding:14px 16px;display:flex;justify-content:space-between;align-items:center;margin-bottom:22px;}
          .stat-v{font-size:22px;font-weight:600;color:#34B37E;}
          .stat-l{font-size:12.5px;color:#9A9A9A;}
          .sec-t{font-size:12.5px;color:#9A9A9A;margin-bottom:12px;font-weight:500;}
          .grid{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;}
          .site{text-decoration:none;color:#EDEDED;background:#171717;border:1px solid #262626;border-radius:12px;padding:12px 6px;display:flex;flex-direction:column;align-items:center;gap:6px;}
          .site-ic{width:34px;height:34px;border-radius:10px;background:#222;color:#34B37E;font-weight:600;display:flex;align-items:center;justify-content:center;font-size:15px;}
          .site-nm{font-size:11.5px;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}
        </style>
        </head>
        <body>
          <div class="head">
            <img class="logo" src="$logoUri" alt="Aegis" />
            <h1>${esc(title)}</h1>
            <p class="sub">${esc(sub)}</p>
          </div>
          <form class="search" onsubmit="event.preventDefault();var v=document.getElementById('q').value.trim();if(v&&window.AegisBridge)window.AegisBridge.navigate(v);">
            <input id="q" type="text" placeholder="${esc(I18n.t(lang, "omnibox_ph"))}" autocomplete="off" />
            <button type="submit">${esc(I18n.t(lang, "err_search"))}</button>
          </form>
          ${if (!isIncognito) """
          <div class="stat">
            <div>
              <div class="stat-l">${esc(I18n.t(lang, "ads_blocked"))}</div>
            </div>
            <div class="stat-v">$totalBlocked</div>
          </div>
          <div class="sec-t">${esc(I18n.t(lang, "recent_sites"))}</div>
          <div class="grid">$sitesHtml</div>
          """ else ""}
        </body>
        </html>
        """.trimIndent()
    }

    fun blockedHtml(lang: String, blockedUrl: String): String {
        val uJs = org.json.JSONObject.quote(blockedUrl)
        return """
        <!DOCTYPE html>
        <html>
        <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width,initial-scale=1" />
        <style>
          *{box-sizing:border-box;margin:0;padding:0;font-family:system-ui,-apple-system,sans-serif;}
          body{background:#100F0F;color:#EDEDED;padding:48px 20px;display:flex;justify-content:center;}
          .card{max-width:460px;width:100%;background:#171717;border:1px solid #3A2323;border-radius:14px;padding:22px;display:flex;flex-direction:column;gap:14px;}
          h1{font-size:19px;color:#F28B82;}
          p{font-size:13.5px;color:#B0B0B0;line-height:1.5;}
          .url{font-family:monospace;font-size:12px;background:#100F0F;border:1px solid #2A2A2A;padding:10px;border-radius:8px;word-break:break-all;}
          .row{display:flex;flex-direction:column;gap:10px;margin-top:6px;}
          .btn{height:42px;border-radius:10px;border:none;background:#34B37E;color:#09130E;font-weight:600;font-size:14px;}
          .link{background:none;border:none;color:#9A9A9A;text-decoration:underline;font-size:13px;padding:8px;}
        </style>
        </head>
        <body>
          <div class="card">
            <h1>${esc(I18n.t(lang, "blocked_title"))}</h1>
            <p>${esc(I18n.t(lang, "blocked_reason"))}</p>
            <div class="url">${esc(blockedUrl)}</div>
            <div class="row">
              <button class="btn" onclick="window.AegisBridge&&window.AegisBridge.goHome()">${esc(I18n.t(lang, "blocked_back"))}</button>
              <button class="link" onclick="window.AegisBridge&&window.AegisBridge.proceedBlocked($uJs)">${esc(I18n.t(lang, "blocked_proceed"))}</button>
            </div>
          </div>
        </body>
        </html>
        """.trimIndent()
    }

    fun errorHtml(logoUri: String, lang: String, failedUrl: String, errorCode: String, description: String): String {
        val uJs = org.json.JSONObject.quote(failedUrl)
        return """
        <!DOCTYPE html>
        <html>
        <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width,initial-scale=1" />
        <style>
          *{box-sizing:border-box;margin:0;padding:0;font-family:system-ui,-apple-system,sans-serif;}
          body{background:#100F0F;color:#EDEDED;padding:42px 20px;display:flex;justify-content:center;}
          .card{max-width:460px;width:100%;background:#171717;border:1px solid #2A2A2A;border-radius:14px;padding:22px;display:flex;flex-direction:column;gap:14px;}
          .top{display:flex;justify-content:space-between;align-items:center;}
          .brand{display:flex;align-items:center;gap:10px;font-weight:600;}
          .brand img{width:28px;height:28px;border-radius:8px;}
          .pill{font-family:monospace;font-size:11px;background:#222;color:#9A9A9A;padding:4px 8px;border-radius:6px;}
          h1{font-size:19px;}
          p{font-size:13.5px;color:#A5A5A5;line-height:1.5;}
          .url{font-family:monospace;font-size:12px;background:#100F0F;border:1px solid #2A2A2A;padding:10px;border-radius:8px;word-break:break-all;}
          .row{display:flex;gap:10px;flex-wrap:wrap;margin-top:4px;}
          .btn{flex:1;height:40px;border-radius:10px;border:1px solid #2C2C2C;background:#222;color:#EDEDED;font-weight:500;font-size:13.5px;}
          .btn-p{background:#34B37E;border-color:#34B37E;color:#09130E;font-weight:600;}
        </style>
        </head>
        <body>
          <div class="card">
            <div class="top">
              <div class="brand"><img src="$logoUri" alt="Aegis" /><span>Aegis Browser</span></div>
              <span class="pill">${esc(errorCode)}</span>
            </div>
            <h1>${esc(I18n.t(lang, "err_title"))}</h1>
            <p>${esc(description)}</p>
            <div class="url">${esc(failedUrl)}</div>
            <div class="row">
              <button class="btn btn-p" onclick="window.AegisBridge&&window.AegisBridge.navigate($uJs)">${esc(I18n.t(lang, "err_retry"))}</button>
              <button class="btn" onclick="window.AegisBridge&&window.AegisBridge.goHome()">${esc(I18n.t(lang, "err_home"))}</button>
            </div>
          </div>
        </body>
        </html>
        """.trimIndent()
    }
}
