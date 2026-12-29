(() => {
  const LOGO_URI = "__AEGIS_LOGO_URI__";
  const i18n = window.__aegisI18n;
  const t = (key, params) => (i18n ? i18n.t(key, params) : key);
  const tabTitle = (tab) => (i18n ? i18n.translateTabTitle(tab) : (tab ? tab.title : ""));
  const wsName = (ws) => (i18n ? i18n.translateWorkspaceName(ws) : (ws ? ws.name : ""));
  const fmtLocale = () => (i18n ? i18n.locale() : "pt-BR");

  const ICONS = {
    shield: '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>',
    moon: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9z"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/>',
    clock: '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
    eyeOff: '<path d="M9.88 9.88a3 3 0 1 0 4.24 4.24"/><path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68"/><path d="M6.61 6.61A13.53 13.53 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61"/><line x1="2" y1="2" x2="22" y2="22"/>',
    search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
    x: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
    pin: '<line x1="12" y1="17" x2="12" y2="22"/><path d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"/>',
    copy: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
    rotateCcw: '<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>',
    terminal: '<polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/>',
    refreshCw: '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
    pause: '<rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/>',
    play: '<polygon points="6 3 20 12 6 21 6 3"/>',
    folder: '<path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/>',
    external: '<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
    lock: '<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
    unlock: '<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/>',
    volume: '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>',
    volumeOff: '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/>',
    split: '<rect width="18" height="18" x="3" y="3" rx="2"/><line x1="12" y1="3" x2="12" y2="21"/>',
    book: '<path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z"/><path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z"/>',
    pip: '<rect width="20" height="14" x="2" y="5" rx="2"/><rect width="8" height="5" x="12" y="12" rx="1"/>',
    camera: '<path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z"/><circle cx="12" cy="13" r="3"/>',
    note: '<path d="M16 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V8Z"/><path d="M15 3v4a2 2 0 0 0 2 2h4"/><path d="M7 13h10"/><path d="M7 17h6"/>',
    crosshair: '<circle cx="12" cy="12" r="10"/><line x1="22" y1="12" x2="18" y2="12"/><line x1="6" y1="12" x2="2" y2="12"/><line x1="12" y1="6" x2="12" y2="2"/><line x1="12" y1="22" x2="12" y2="18"/>',
    layers: '<polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 17 12 22 22 17"/><polyline points="2 12 12 17 22 12"/>',
    star: '<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>',
    languages: '<path d="m5 8 6 6"/><path d="m4 14 6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="m22 22-5-10-5 10"/><path d="M14 18h6"/>',
    key: '<circle cx="7.5" cy="15.5" r="5.5"/><path d="m21 2-9.6 9.6"/><path d="m15.5 7.5 3 3L22 7l-3-3"/>',
    eye: '<path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/>',
    window: '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/>',
    printer: '<polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><rect width="12" height="8" x="6" y="14"/>',
    contrast: '<circle cx="12" cy="12" r="9"/><path d="M12 3v18a9 9 0 0 0 0-18z" fill="currentColor" opacity="0.28"/>',
    plus: '<path d="M12 5v14"/><path d="M5 12h14"/>',
  };

  function icon(name, size = 16) {
    const body = ICONS[name] || ICONS.shield;
    return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;
  }

  const state = {
    tabs: [],
    activeTabId: "",
    splitTabId: null,
    workspaces: [{ id: "default", name: "Pessoal" }],
    activeWorkspaceId: "default",
    adblock: {
      enabled: true,
      stats: { total_blocked: 0, bytes_saved_est: 0, time_saved_ms_est: 0, rules_count: 0 },
      allowed_sites: [],
      custom_domains: [],
      current_domain: "",
      current_site_allowed: false,
      current_tab_blocked: 0,
    },
    downloads: [],
    history: [],
    bookmarks: [],
    topSites: [],
    settings: {
      search_engine: "google",
      auto_suspend_secs: 180,
      download_threads: 8,
      download_dir: "",
      show_bookmarks_bar: true,
      cosmetic_filtering: true,
      block_trackers: true,
      theme: "dark",
      accent_color: "emerald",
      vertical_tabs: false,
      restore_session: true,
      accelerated_downloads: true,
      block_cookie_banners: true,
      strip_tracking_params: true,
      sponsorblock_enabled: true,
      auto_check_updates: true,
      update_manifest_url: "",
      translate_target_lang: "pt",
      ui_language: "pt-BR",
    },
    notes: "",
    darkSites: [],
    sitePermissions: {},
    passwords: [],
    passwordFilter: "",
    revealedPassIds: new Set(),
    pendingPasswordPrompt: null,
    pendingScriptDialog: null,
    omniSugOpen: false,
    translateBarOpen: false,
    clearDataOpen: false,
    updateStatus: {
      current_version: "1.4.2",
      latest_version: null,
      update_available: false,
      download_url: null,
      notes: null,
      checking: false,
      downloading: false,
      last_checked: null,
      error: null,
    },
    appVersion: "1.4.2",
    fullscreen: false,
    findOpen: false,
    cmdOpen: false,
    cmdItems: [],
    cmdIndex: 0,
    dragTabId: null,
    sidebar: null,
    historyFilter: "",
    lastRenderedInternalKey: "",
    onboardingDone: true,
    detectedBrowsers: [],
    selectedBrowserId: "",
    lastImportSummary: null,
  };

  let notesSaveTimer = null;

  function send(payload) {
    const raw = JSON.stringify(payload);
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.aegis) {
      window.webkit.messageHandlers.aegis.postMessage(raw);
    } else if (window.chrome && window.chrome.webview) {
      window.chrome.webview.postMessage(raw);
    }
  }

  function activeTab() {
    return state.tabs.find((t) => t.id === state.activeTabId) || state.tabs[0] || null;
  }

  function esc(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function formatBytes(bytes) {
    if (!bytes || bytes <= 0) return "0 B";
    const units = ["B", "KB", "MB", "GB"];
    let i = 0;
    let v = bytes;
    while (v >= 1024 && i < units.length - 1) {
      v /= 1024;
      i++;
    }
    return `${v.toFixed(i === 0 ? 0 : 1)} ${units[i]}`;
  }

  function formatTimeSaved(ms) {
    const secs = Math.floor((ms || 0) / 1000);
    if (secs < 60) return `${secs} s`;
    const mins = Math.floor(secs / 60);
    if (mins < 60) return `${mins} min`;
    return `${(mins / 60).toFixed(1)} h`;
  }

  function showToast(kind, message) {
    const box = document.getElementById("toast-container");
    const el = document.createElement("div");
    const text = i18n ? i18n.translateToast(message) : message;
    el.className = `toast ${kind || "info"}`;
    el.innerHTML = `<span class="toast-dot"></span><span>${esc(text)}</span>`;
    box.appendChild(el);
    setTimeout(() => {
      el.style.opacity = "0";
      el.style.transition = "opacity 180ms cubic-bezier(0.22, 1, 0.36, 1)";
      setTimeout(() => el.remove(), 200);
    }, 3400);
  }

  function syncOverlayState() {
    const menuOpen = !document.getElementById("tab-context-menu").classList.contains("hidden");
    const anyOverlay =
      menuOpen ||
      state.cmdOpen ||
      state.clearDataOpen ||
      state.omniSugOpen ||
      Boolean(state.pendingScriptDialog);
    send({ cmd: "set_overlay_open", open: anyOverlay });
  }

  function isCleanHttpUrl(u) {
    if (!u || (!u.startsWith("http://") && !u.startsWith("https://"))) return false;
    try {
      const parsed = new URL(u);
      const host = (parsed.hostname || "").trim();
      return host.includes(".") && !host.endsWith(".") && !host.startsWith(".");
    } catch (_) {
      return false;
    }
  }

  function collectOmniboxSuggestions(rawQuery) {
    const q = (rawQuery || "").trim().toLowerCase();
    if (!q) return [];
    const seen = new Set();
    const out = [];

    const pushItem = (title, url, badge) => {
      if (out.length >= 7 || !isCleanHttpUrl(url)) return;
      const norm = url.replace(/\/+$/, "").toLowerCase();
      if (seen.has(norm)) return;
      const titleLow = (title || "").toLowerCase();
      if (!titleLow.includes(q) && !norm.includes(q)) return;
      seen.add(norm);
      out.push({ title: title || url, url, badge });
    };

    for (const b of state.bookmarks || []) {
      pushItem(b.title, b.url, t("sug_bookmark"));
    }
    for (const ts of state.topSites || []) {
      pushItem(ts.title, ts.url, t("sug_top"));
    }
    for (const h of state.history || []) {
      pushItem(h.title, h.url, t("history"));
    }
    return out;
  }

  function closeOmniboxSuggestions() {
    const box = document.getElementById("omnibox-suggestions");
    if (box) {
      box.classList.add("hidden");
      box.innerHTML = "";
    }
    if (state.omniSugOpen) {
      state.omniSugOpen = false;
      syncOverlayState();
    }
  }

  function renderOmniboxSuggestions(rawQuery) {
    const box = document.getElementById("omnibox-suggestions");
    if (!box) return;
    const items = collectOmniboxSuggestions(rawQuery);
    if (!items.length) {
      closeOmniboxSuggestions();
      return;
    }
    box.innerHTML = items
      .map(
        (it) => `
      <button type="button" class="omni-sug-item" data-url="${esc(it.url)}" role="option">
        <span class="omni-sug-main">
          <span class="omni-sug-title">${esc(it.title)}</span>
          <span class="omni-sug-url">${esc(it.url)}</span>
        </span>
        <span class="omni-sug-badge">${esc(it.badge)}</span>
      </button>`
      )
      .join("");
    box.querySelectorAll(".omni-sug-item").forEach((btn) => {
      btn.addEventListener("mousedown", (e) => {
        e.preventDefault();
        const targetUrl = btn.dataset.url;
        const cur = activeTab();
        closeOmniboxSuggestions();
        if (cur && targetUrl) {
          send({ cmd: "navigate", tab_id: cur.id, input: targetUrl });
          const inp = document.getElementById("omnibox-input");
          if (inp) inp.blur();
        }
      });
    });
    box.classList.remove("hidden");
    if (!state.omniSugOpen) {
      state.omniSugOpen = true;
      syncOverlayState();
    }
  }

  function applyThemeAndLayoutClasses() {
    const s = state.settings;
    if (i18n) i18n.setLang(s.ui_language || "pt-BR");
    document.body.classList.toggle("theme-light", s.theme === "light");
    document.body.classList.remove("accent-copper", "accent-cobalt", "accent-emerald", "accent-neutral");
    document.body.classList.add(`accent-${s.accent_color || "emerald"}`);
    document.body.classList.toggle("fullscreen-mode", state.fullscreen);

    const vTabs = Boolean(s.vertical_tabs);
    document.getElementById("tab-strip").classList.toggle("hidden", vTabs);
    document.getElementById("vertical-tabs-rail").classList.toggle("hidden", !vTabs);
    document.getElementById("btn-vertical-tabs").classList.toggle("active", vTabs);

    syncLayoutOffsets();
  }

  function syncLayoutOffsets() {
    const header = document.getElementById("chrome-top");
    if (header && !state.fullscreen) {
      const h = Math.round(header.getBoundingClientRect().height);
      if (h >= 40) send({ cmd: "set_top_offset", height: h });
    }
    const leftW = !state.fullscreen && state.settings.vertical_tabs ? 240 : 0;
    send({ cmd: "set_left_offset", width: leftW });
  }

  function toggleSidebar(panel) {
    state.sidebar = state.sidebar === panel ? null : panel;
    send({ cmd: "set_sidebar", panel: state.sidebar });
    renderSidebar();
    updateToolbarActiveStates();
  }

  function setFindBarOpen(open) {
    state.findOpen = open;
    const bar = document.getElementById("find-bar");
    bar.classList.toggle("hidden", !open);
    syncLayoutOffsets();
    if (open) {
      const inp = document.getElementById("find-input");
      inp.focus();
      inp.select();
    } else {
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "find_clear", tab_id: cur.id });
    }
  }

  function setTranslateBarOpen(open) {
    state.translateBarOpen = open;
    const bar = document.getElementById("translate-bar");
    bar.classList.toggle("hidden", !open);
    document.getElementById("btn-translate").classList.toggle("active", open);
    if (open) {
      const sel = document.getElementById("translate-lang");
      if (sel && state.settings.translate_target_lang) {
        sel.value = state.settings.translate_target_lang;
      }
    }
    syncLayoutOffsets();
  }

  function showSavePasswordPrompt(promptData) {
    state.pendingPasswordPrompt = promptData;
    const bar = document.getElementById("save-pass-bar");
    const lbl = document.getElementById("save-pass-label");
    const uInp = document.getElementById("save-pass-user");
    const pInp = document.getElementById("save-pass-secret");
    if (!promptData) {
      bar.classList.add("hidden");
      if (pInp) {
        pInp.value = "";
        pInp.type = "password";
      }
      if (uInp) uInp.value = "";
      syncLayoutOffsets();
      return;
    }
    const verb = promptData.is_update ? t("update_pass_in") : t("save_pass_in");
    lbl.innerHTML = `${esc(verb)} <strong class="mono">${esc(promptData.domain)}</strong>?`;
    if (uInp) uInp.value = promptData.username || "";
    if (pInp) {
      pInp.value = promptData.password || "";
      pInp.type = "password";
    }
    bar.classList.remove("hidden");
    syncLayoutOffsets();
  }

  function setClearDataModalOpen(open) {
    state.clearDataOpen = open;
    document.getElementById("clear-data-backdrop").classList.toggle("hidden", !open);
    syncOverlayState();
  }

  function showScriptDialog(dlg) {
    state.pendingScriptDialog = dlg;
    const bd = document.getElementById("script-dialog-backdrop");
    if (!dlg) {
      bd.classList.add("hidden");
      syncOverlayState();
      return;
    }
    const titleEl = document.getElementById("sd-title");
    const domEl = document.getElementById("sd-domain");
    const msgEl = document.getElementById("sd-message");
    const inpEl = document.getElementById("sd-input");
    const cancelBtn = document.getElementById("sd-cancel");
    const okBtn = document.getElementById("sd-ok");

    domEl.textContent = dlg.domain || "Aegis Browser";
    if (dlg.kind === "beforeunload") {
      titleEl.textContent = t("sd_leave_title");
      msgEl.textContent = dlg.message || t("sd_leave_msg");
      okBtn.textContent = t("sd_leave_btn");
      cancelBtn.textContent = t("cancel");
      cancelBtn.classList.remove("hidden");
      inpEl.classList.add("hidden");
    } else if (dlg.kind === "alert") {
      titleEl.textContent = t("sd_site_says");
      msgEl.textContent = dlg.message || "";
      okBtn.textContent = "OK";
      cancelBtn.classList.add("hidden");
      inpEl.classList.add("hidden");
    } else if (dlg.kind === "prompt") {
      titleEl.textContent = t("sd_site_says");
      msgEl.textContent = dlg.message || "";
      okBtn.textContent = "OK";
      cancelBtn.textContent = t("cancel");
      cancelBtn.classList.remove("hidden");
      inpEl.value = dlg.default_text || "";
      inpEl.classList.remove("hidden");
    } else {
      titleEl.textContent = t("sd_site_says");
      msgEl.textContent = dlg.message || "";
      okBtn.textContent = t("sd_confirm");
      cancelBtn.textContent = t("cancel");
      cancelBtn.classList.remove("hidden");
      inpEl.classList.add("hidden");
    }
    bd.classList.remove("hidden");
    syncOverlayState();
    if (dlg.kind === "prompt") {
      setTimeout(() => { inpEl.focus(); inpEl.select(); }, 20);
    } else {
      setTimeout(() => okBtn.focus(), 20);
    }
  }

  function respondScriptDialog(accept) {
    const dlg = state.pendingScriptDialog;
    if (!dlg) return;
    const inpEl = document.getElementById("sd-input");
    const resultText = dlg.kind === "prompt" && accept ? inpEl.value : null;
    showScriptDialog(null);
    send({
      cmd: "script_dialog_respond",
      id: dlg.id,
      accept,
      result_text: resultText,
    });
  }

  function updateToolbarActiveStates() {
    document.getElementById("btn-shields").classList.toggle("active", state.sidebar === "shields");
    document.getElementById("btn-passwords").classList.toggle("active", state.sidebar === "passwords");
    document.getElementById("btn-notes").classList.toggle("active", state.sidebar === "notes");
    document.getElementById("btn-downloads").classList.toggle("active", state.sidebar === "downloads");
    document.getElementById("btn-history").classList.toggle("active", state.sidebar === "history");
    document.getElementById("btn-settings").classList.toggle("active", state.sidebar === "settings");
    document.getElementById("btn-vertical-tabs").classList.toggle("active", Boolean(state.settings.vertical_tabs));
    document.getElementById("btn-split").classList.toggle("active", Boolean(state.splitTabId));
  }

  function closeContextMenu() {
    const menu = document.getElementById("tab-context-menu");
    if (!menu.classList.contains("hidden")) {
      menu.classList.add("hidden");
      syncOverlayState();
    }
  }

  // ===== PALETA DE COMANDOS (CTRL+K) =====
  function setCommandPaletteOpen(open) {
    state.cmdOpen = open;
    const backdrop = document.getElementById("cmd-backdrop");
    backdrop.classList.toggle("hidden", !open);
    syncOverlayState();
    if (open) {
      const inp = document.getElementById("cmd-input");
      inp.value = "";
      updateCommandPalette("");
      inp.focus();
    }
  }

  function updateCommandPalette(query) {
    const q = query.trim().toLowerCase();
    const cur = activeTab();
    const items = [];

    // Abas abertas
    for (const tab of state.tabs) {
      const displayTitle = tabTitle(tab);
      if (!q || displayTitle.toLowerCase().includes(q) || tab.url.toLowerCase().includes(q)) {
        const ws = state.workspaces.find((w) => w.id === tab.workspace_id);
        items.push({
          icon: "layers",
          label: displayTitle,
          meta: ws ? wsName(ws) : t("cmd_tab"),
          run: () => send({ cmd: "switch_tab", id: tab.id }),
        });
      }
    }

    // Espaços de Trabalho
    for (const w of state.workspaces) {
      const label = `${t("cmd_ws_prefix")}: ${wsName(w)}`;
      if (!q || label.toLowerCase().includes(q)) {
        items.push({
          icon: "layers",
          label,
          meta: w.id === state.activeWorkspaceId ? t("cmd_active") : t("cmd_switch"),
          run: () => send({ cmd: "switch_workspace", id: w.id }),
        });
      }
    }

    // Ações rápidas
    const curDom = state.adblock.current_domain || "";
    const actions = [
      { icon: "window", label: t("cmd_open_win"), meta: "Ctrl N", run: () => send({ cmd: "new_window", url: null }) },
      { icon: "languages", label: t("cmd_open_settings"), meta: t("settings"), run: () => cur && send({ cmd: "navigate", tab_id: cur.id, input: "aegis://settings" }) },
      { icon: "languages", label: t("cmd_translate_pick"), meta: t("cmd_translator"), run: () => cur && !cur.is_internal && setTranslateBarOpen(true) },
      { icon: "languages", label: t("cmd_translate_pt"), meta: "PT", run: () => cur && !cur.is_internal && send({ cmd: "translate_page", tab_id: cur.id, target_lang: "pt" }) },
      { icon: "languages", label: t("cmd_translate_en"), meta: "EN", run: () => cur && !cur.is_internal && send({ cmd: "translate_page", tab_id: cur.id, target_lang: "en" }) },
      { icon: "languages", label: t("cmd_translate_es"), meta: "ES", run: () => cur && !cur.is_internal && send({ cmd: "translate_page", tab_id: cur.id, target_lang: "es" }) },
      { icon: "clock", label: t("cmd_clear_data"), meta: "Ctrl Shift Del", run: () => setClearDataModalOpen(true) },
      { icon: "contrast", label: curDom && state.darkSites.includes(curDom) ? t("cmd_dark_off", { dom: curDom }) : t("cmd_dark_on"), meta: "Site", run: () => curDom && send({ cmd: "toggle_site_dark_mode", domain: curDom }) },
      { icon: "key", label: t("cmd_open_vault"), meta: "DPAPI", run: () => toggleSidebar("passwords") },
      { icon: "star", label: state.settings.show_bookmarks_bar ? t("cmd_bm_hide") : t("cmd_bm_show"), meta: "Ctrl Shift B", run: () => send({ cmd: "toggle_bookmarks_bar" }) },
      { icon: "split", label: state.splitTabId ? t("cmd_split_close") : t("cmd_split_open"), meta: "Split", run: () => send({ cmd: "toggle_split_view", tab_id: null }) },
      { icon: "pip", label: t("pip_tip"), meta: t("cmd_video"), run: () => cur && send({ cmd: "toggle_picture_in_picture", tab_id: cur.id }) },
      { icon: "volume", label: t("cmd_vol", { vol: 50 }), meta: t("cmd_audio"), run: () => cur && !cur.is_internal && send({ cmd: "set_tab_volume", id: cur.id, volume: 50 }) },
      { icon: "volume", label: t("cmd_vol_default"), meta: t("cmd_audio"), run: () => cur && !cur.is_internal && send({ cmd: "set_tab_volume", id: cur.id, volume: 100 }) },
      { icon: "volume", label: t("cmd_vol_boost", { vol: 150 }), meta: t("cmd_audio"), run: () => cur && !cur.is_internal && send({ cmd: "set_tab_volume", id: cur.id, volume: 150 }) },
      { icon: "volume", label: t("cmd_vol_boost", { vol: 200 }), meta: t("cmd_audio"), run: () => cur && !cur.is_internal && send({ cmd: "set_tab_volume", id: cur.id, volume: 200 }) },
      { icon: "camera", label: t("cmd_screenshot"), meta: "Ctrl Shift S", run: () => cur && send({ cmd: "capture_screenshot", tab_id: cur.id }) },
      { icon: "printer", label: t("cmd_print"), meta: "Ctrl P", run: () => cur && !cur.is_internal && send({ cmd: "print_page", tab_id: cur.id }) },
      { icon: "note", label: t("cmd_notes"), meta: t("cmd_panel"), run: () => toggleSidebar("notes") },
      { icon: "eyeOff", label: t("new_incognito"), meta: "Ctrl Shift N", run: () => send({ cmd: "new_tab", url: null, incognito: true }) },
      { icon: "layers", label: state.settings.vertical_tabs ? t("cmd_vtabs_h") : t("cmd_vtabs_v"), meta: "Layout", run: () => send({ cmd: "set_vertical_tabs", enabled: !state.settings.vertical_tabs }) },
      { icon: "moon", label: state.settings.theme === "dark" ? t("cmd_theme_light") : t("cmd_theme_dark"), meta: t("cmd_theme"), run: () => send({ cmd: "set_theme", theme: state.settings.theme === "dark" ? "light" : "dark", accent_color: state.settings.accent_color }) },
      { icon: "refreshCw", label: t("cmd_check_updates"), meta: "Update", run: () => send({ cmd: "check_for_updates" }) },
      { icon: "external", label: t("cmd_default_browser"), meta: "Windows", run: () => send({ cmd: "open_default_browser_settings" }) },
      { icon: "download", label: t("cmd_open_downloads"), meta: "Ctrl J", run: () => toggleSidebar("downloads") },
      { icon: "clock", label: t("cmd_open_history"), meta: "Ctrl H", run: () => toggleSidebar("history") },
    ];

    for (const a of actions) {
      if (!q || a.label.toLowerCase().includes(q) || a.meta.toLowerCase().includes(q)) {
        items.push(a);
      }
    }

    state.cmdItems = items.slice(0, 14);
    state.cmdIndex = 0;
    renderCommandPaletteList();
  }

  function renderCommandPaletteList() {
    const list = document.getElementById("cmd-list");
    if (!state.cmdItems.length) {
      list.innerHTML = `<div style="padding:12px" class="card-sub">${esc(t("cmd_empty"))}</div>`;
      return;
    }
    list.innerHTML = state.cmdItems
      .map(
        (it, idx) => `
      <button type="button" class="cmd-item ${idx === state.cmdIndex ? "active" : ""}" data-cmd-idx="${idx}">
        <span class="cmd-item-left">${icon(it.icon, 15)}<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(it.label)}</span></span>
        <span class="meta-tag">${esc(it.meta)}</span>
      </button>
    `
      )
      .join("");

    list.querySelectorAll("[data-cmd-idx]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const it = state.cmdItems[parseInt(btn.dataset.cmdIdx, 10)];
        setCommandPaletteOpen(false);
        if (it) it.run();
      });
    });
  }

  // ===== WORKSPACES & TABS =====
  function renderWorkspaces() {
    const sel = document.getElementById("ws-select-top");
    sel.innerHTML = state.workspaces
      .map((w) => `<option value="${esc(w.id)}" ${w.id === state.activeWorkspaceId ? "selected" : ""}>${esc(wsName(w))}</option>`)
      .join("");

    const railWs = document.getElementById("vtabs-workspaces");
    railWs.innerHTML = state.workspaces
      .map(
        (w) => `<button type="button" class="ws-chip ${w.id === state.activeWorkspaceId ? "active" : ""}" data-ws-id="${esc(w.id)}">${esc(wsName(w))}</button>`
      )
      .join("");
    railWs.querySelectorAll("[data-ws-id]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "switch_workspace", id: btn.dataset.wsId }));
    });
  }

  function renderSplitBar() {
    const bar = document.getElementById("split-bar");
    const hasSplit = Boolean(state.splitTabId);
    bar.classList.toggle("hidden", !hasSplit);
    if (hasSplit) {
      const leftTab = activeTab();
      const rightTab = state.tabs.find((x) => x.id === state.splitTabId);
      document.getElementById("split-left-name").textContent = leftTab ? tabTitle(leftTab).slice(0, 28) : t("left");
      document.getElementById("split-right-name").textContent = rightTab ? tabTitle(rightTab).slice(0, 28) : t("right");
    }
    updateToolbarActiveStates();
    syncLayoutOffsets();
  }

  function renderTabIcon(t) {
    if (t.is_loading) return `<span class="tab-icon-slot"><span class="tab-spinner"></span></span>`;
    if (t.is_incognito && t.is_internal) return `<span class="tab-icon-slot">${icon("eyeOff", 14)}</span>`;
    if (t.is_internal) return `<span class="tab-icon-slot"><img class="tab-favicon" src="${LOGO_URI}" alt="" /></span>`;
    if (t.favicon) return `<span class="tab-icon-slot"><img class="tab-favicon" src="${esc(t.favicon)}" onerror="this.style.display='none'" /></span>`;
    return `<span class="tab-icon-slot"><img class="tab-favicon" src="${LOGO_URI}" alt="" /></span>`;
  }

  function renderTabAudioBtn(tab) {
    const vol = typeof tab.volume === "number" ? tab.volume : 100;
    const customVol = vol !== 100;
    if (!tab.is_audible && !tab.is_muted && !customVol) return "";
    const tag = !tab.is_muted && customVol ? `<span class="tab-vol-tag">${vol}%</span>` : "";
    const tip = tab.is_muted
      ? t("tab_audio_muted_tip")
      : t("tab_audio_vol_tip", { vol });
    return `<button type="button" class="tab-audio-btn ${tab.is_muted ? "muted" : ""}" data-mute="${esc(tab.id)}" title="${esc(tip)}">${icon(tab.is_muted ? "volumeOff" : "volume", 13)}${tag}</button>`;
  }

  function bindTabListeners(root, selector) {
    root.querySelectorAll(selector).forEach((el) => {
      const id = el.dataset.tab;
      el.addEventListener("click", (e) => {
        if (e.target.closest(".tab-close") || e.target.closest(".tab-audio-btn")) return;
        send({ cmd: "switch_tab", id });
      });
      el.addEventListener("auxclick", (e) => {
        if (e.button === 1) send({ cmd: "close_tab", id });
      });
      el.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        openTabContextMenu(e.clientX, e.clientY, id);
      });

      // Drag and drop para reordenar abas
      el.addEventListener("dragstart", (e) => {
        state.dragTabId = id;
        e.dataTransfer.effectAllowed = "move";
      });
      el.addEventListener("dragover", (e) => {
        e.preventDefault();
        if (state.dragTabId && state.dragTabId !== id) {
          el.classList.add("drag-over");
        }
      });
      el.addEventListener("dragleave", () => el.classList.remove("drag-over"));
      el.addEventListener("drop", (e) => {
        e.preventDefault();
        el.classList.remove("drag-over");
        if (state.dragTabId && state.dragTabId !== id) {
          send({ cmd: "reorder_tab", from_id: state.dragTabId, to_id: id });
        }
        state.dragTabId = null;
      });
      el.addEventListener("dragend", () => {
        state.dragTabId = null;
        root.querySelectorAll(".drag-over").forEach((x) => x.classList.remove("drag-over"));
      });
    });

    root.querySelectorAll(".tab-close").forEach((btn) => {
      btn.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ cmd: "close_tab", id: btn.dataset.close });
      });
    });

    root.querySelectorAll(".tab-audio-btn").forEach((btn) => {
      btn.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ cmd: "toggle_mute_tab", id: btn.dataset.mute });
      });
    });
  }

  function renderTabs() {
    const cur = activeTab();
    document.body.classList.toggle("incognito-mode", Boolean(cur && cur.is_incognito));
    renderWorkspaces();

    const wsTabs = state.tabs.filter((t) => t.workspace_id === state.activeWorkspaceId);
    const visibleTabs = wsTabs.length ? wsTabs : state.tabs;

    // Horizontal
    const hContainer = document.getElementById("tabs-container");
    hContainer.innerHTML = visibleTabs
      .map((tab) => {
        const titleTxt = tabTitle(tab);
        const cls = [
          "tab-item",
          tab.id === state.activeTabId ? "active" : "",
          tab.id === state.splitTabId ? "split-peer" : "",
          tab.is_incognito ? "incognito" : "",
          tab.is_pinned ? "pinned" : "",
          tab.is_suspended ? "suspended" : "",
        ]
          .filter(Boolean)
          .join(" ");
        const sleepBadge = tab.is_suspended ? `<span class="tab-sleep" title="${esc(t("tab_suspended"))}">${icon("moon", 13)}</span>` : "";
        const audioBtn = tab.is_pinned ? "" : renderTabAudioBtn(tab);
        const closeBtn = tab.is_pinned
          ? ""
          : `<button class="tab-close" data-close="${esc(tab.id)}" title="${esc(t("tab_close"))}" aria-label="${esc(t("tab_close"))}">${icon("x", 13)}</button>`;

        return `
          <div class="${cls}" draggable="true" role="tab" aria-selected="${tab.id === state.activeTabId}" data-tab="${esc(tab.id)}" title="${esc(titleTxt)}">
            ${renderTabIcon(tab)}
            ${tab.is_pinned ? "" : `<span class="tab-title">${esc(titleTxt)}</span>`}
            ${audioBtn}
            ${sleepBadge}
            ${closeBtn}
          </div>
        `;
      })
      .join("");
    bindTabListeners(hContainer, ".tab-item");

    // Vertical
    const vContainer = document.getElementById("vtabs-list");
    document.getElementById("vtabs-count").textContent = String(visibleTabs.length);
    vContainer.innerHTML = visibleTabs
      .map((tab) => {
        const titleTxt = tabTitle(tab);
        const cls = [
          "vtab-row",
          tab.id === state.activeTabId ? "active" : "",
          tab.id === state.splitTabId ? "split-peer" : "",
          tab.is_suspended ? "suspended" : "",
        ]
          .filter(Boolean)
          .join(" ");
        const sleepBadge = tab.is_suspended ? `<span class="tab-sleep" title="${esc(t("tab_suspended"))}">${icon("moon", 13)}</span>` : "";
        const pinBadge = tab.is_pinned ? `<span class="tab-sleep" title="${esc(t("tab_pinned"))}">${icon("pin", 12)}</span>` : "";
        const audioBtn = renderTabAudioBtn(tab);
        const closeBtn = tab.is_pinned
          ? ""
          : `<button class="tab-close" data-close="${esc(tab.id)}" title="${esc(t("tab_close"))}" aria-label="${esc(t("tab_close"))}">${icon("x", 13)}</button>`;
        return `
          <div class="${cls}" draggable="true" role="tab" aria-selected="${tab.id === state.activeTabId}" data-tab="${esc(tab.id)}" title="${esc(titleTxt)}">
            ${renderTabIcon(tab)}
            <span class="tab-title">${esc(titleTxt)}</span>
            ${audioBtn}
            ${pinBadge}
            ${sleepBadge}
            ${closeBtn}
          </div>
        `;
      })
      .join("");
    bindTabListeners(vContainer, ".vtab-row");

    renderNavBar();
    renderSplitBar();
    renderInternalPage(false);
  }

  function openTabContextMenu(x, y, tabId) {
    const tab = state.tabs.find((x) => x.id === tabId);
    if (!tab) return;
    const vol = typeof tab.volume === "number" ? tab.volume : 100;
    const menu = document.getElementById("tab-context-menu");
    menu.innerHTML = `
      ${
        !tab.is_internal
          ? `
        <div class="ctx-vol-box" id="ctx-vol-box">
          <div class="ctx-vol-head">
            <span>${esc(t("tab_volume"))}</span>
            <span class="ctx-vol-val ${vol > 100 ? "boosted" : ""}" id="ctx-vol-val">${tab.is_muted ? esc(t("muted")) : `${vol}%`}</span>
          </div>
          <input type="range" class="ctx-vol-range" id="ctx-vol-range" min="0" max="200" step="5" value="${tab.is_muted ? 0 : vol}" />
          <div class="ctx-vol-presets">
            ${[0, 50, 100, 150, 200]
              .map(
                (p) =>
                  `<button type="button" class="ctx-vol-preset ${(!tab.is_muted && vol === p) || (tab.is_muted && p === 0) ? "active" : ""}" data-vol="${p}">${p}%</button>`
              )
              .join("")}
          </div>
        </div>
        <div class="ctx-sep"></div>
      `
          : ""
      }
      ${
        !tab.is_internal && tab.id !== state.activeTabId
          ? `<button class="ctx-item" data-act="split"><span class="ctx-item-left">${icon("split", 14)}<span>${esc(t("ctx_open_split"))}</span></span></button>`
          : ""
      }
      ${
        !tab.is_internal
          ? `<button class="ctx-item" data-act="new_win"><span class="ctx-item-left">${icon("window", 14)}<span>${esc(t("ctx_move_win"))}</span></span></button>`
          : ""
      }
      <button class="ctx-item" data-act="mute">
        <span class="ctx-item-left">${icon(tab.is_muted ? "volume" : "volumeOff", 14)}<span>${esc(tab.is_muted ? t("ctx_unmute") : t("ctx_mute"))}</span></span>
      </button>
      <button class="ctx-item" data-act="pin">
        <span class="ctx-item-left">${icon("pin", 14)}<span>${esc(tab.is_pinned ? t("ctx_unpin") : t("ctx_pin"))}</span></span>
      </button>
      <button class="ctx-item" data-act="dup">
        <span class="ctx-item-left">${icon("copy", 14)}<span>${esc(t("ctx_dup"))}</span></span>
      </button>
      ${
        !tab.is_internal && tab.id !== state.activeTabId
          ? `<button class="ctx-item" data-act="suspend"><span class="ctx-item-left">${icon("moon", 14)}<span>${esc(t("ctx_suspend"))}</span></span></button>`
          : ""
      }
      <button class="ctx-item" data-act="reopen">
        <span class="ctx-item-left">${icon("rotateCcw", 14)}<span>${esc(t("ctx_reopen"))}</span></span>
        <kbd class="kbd">Ctrl Shift T</kbd>
      </button>
      <div class="ctx-sep"></div>
      ${
        !tab.is_internal
          ? `<button class="ctx-item" data-act="devtools"><span class="ctx-item-left">${icon("terminal", 14)}<span>${esc(t("ctx_inspect"))}</span></span><kbd class="kbd">F12</kbd></button>`
          : ""
      }
      <button class="ctx-item danger" data-act="close">
        <span class="ctx-item-left">${icon("x", 14)}<span>${esc(t("tab_close"))}</span></span>
        <kbd class="kbd">Ctrl W</kbd>
      </button>
    `;
    menu.style.left = `${Math.min(x, window.innerWidth - 256)}px`;
    menu.style.top = `${Math.min(y, window.innerHeight - 368)}px`;
    menu.classList.remove("hidden");
    syncOverlayState();

    const volBox = document.getElementById("ctx-vol-box");
    if (volBox) {
      volBox.addEventListener("click", (e) => e.stopPropagation());
      const range = document.getElementById("ctx-vol-range");
      const valEl = document.getElementById("ctx-vol-val");
      const applyVol = (v) => {
        const clamped = Math.max(0, Math.min(200, v));
        range.value = String(clamped);
        valEl.textContent = clamped === 0 ? t("muted") : `${clamped}%`;
        valEl.classList.toggle("boosted", clamped > 100);
        volBox.querySelectorAll(".ctx-vol-preset").forEach((b) => {
          b.classList.toggle("active", parseInt(b.dataset.vol, 10) === clamped);
        });
        send({ cmd: "set_tab_volume", id: tabId, volume: clamped });
      };
      range.addEventListener("input", (e) => applyVol(parseInt(e.target.value, 10)));
      volBox.querySelectorAll(".ctx-vol-preset").forEach((b) => {
        b.addEventListener("click", (e) => {
          e.stopPropagation();
          applyVol(parseInt(b.dataset.vol, 10));
        });
      });
    }

    menu.querySelectorAll(".ctx-item").forEach((btn) => {
      btn.addEventListener("click", () => {
        const act = btn.dataset.act;
        closeContextMenu();
        if (act === "split") send({ cmd: "toggle_split_view", tab_id: tabId });
        if (act === "new_win") send({ cmd: "move_tab_to_new_window", id: tabId });
        if (act === "mute") send({ cmd: "toggle_mute_tab", id: tabId });
        if (act === "pin") send({ cmd: "toggle_pin_tab", id: tabId });
        if (act === "dup") send({ cmd: "duplicate_tab", id: tabId });
        if (act === "suspend") send({ cmd: "suspend_tab", tab_id: tabId });
        if (act === "reopen") send({ cmd: "reopen_closed_tab" });
        if (act === "devtools") send({ cmd: "open_devtools", tab_id: tabId });
        if (act === "close") send({ cmd: "close_tab", id: tabId });
      });
    });
  }

  document.addEventListener("click", () => {
    closeContextMenu();
  });

  function renderNavBar() {
    const cur = activeTab();
    if (!cur) return;

    document.getElementById("btn-back").disabled = !cur.can_go_back || cur.is_internal;
    document.getElementById("btn-forward").disabled = !cur.can_go_forward || cur.is_internal;
    document.getElementById("btn-site-dark").disabled = cur.is_internal;
    document.getElementById("btn-translate").disabled = cur.is_internal;
    document.getElementById("btn-pip").disabled = cur.is_internal;
    document.getElementById("btn-screenshot").disabled = cur.is_internal;

    const curDom = state.adblock.current_domain || "";
    const isDarkActive = Boolean(!cur.is_internal && curDom && state.darkSites.includes(curDom));
    document.getElementById("btn-site-dark").classList.toggle("active", isDarkActive);

    const input = document.getElementById("omnibox-input");
    if (document.activeElement !== input) {
      if (cur.url === "aegis://newtab") {
        input.value = "";
      } else if (cur.url.startsWith("aegis://error?") || cur.url.startsWith("aegis://blocked?")) {
        try {
          const qs = new URLSearchParams(cur.url.split("?")[1] || "");
          input.value = qs.get("url") || cur.url;
        } catch (_) {
          input.value = cur.url;
        }
      } else {
        input.value = cur.url;
      }
    }

    const sec = document.getElementById("omnibox-security");
    if (cur.is_internal) {
      sec.className = "omnibox-icon";
      sec.innerHTML = icon("search", 15);
      sec.title = t("internal_page");
    } else if (cur.is_secure) {
      sec.className = "omnibox-icon secure";
      sec.innerHTML = icon("lock", 15);
      sec.title = t("secure_conn");
    } else {
      sec.className = "omnibox-icon insecure";
      sec.innerHTML = icon("unlock", 15);
      sec.title = t("insecure_conn");
    }

    const zoomBtn = document.getElementById("btn-zoom-reset");
    const zoomPct = Math.round((cur.zoom || 1.0) * 100);
    if (!cur.is_internal && zoomPct !== 100) {
      zoomBtn.textContent = `${zoomPct}%`;
      zoomBtn.classList.remove("hidden");
    } else {
      zoomBtn.classList.add("hidden");
    }

    const isBm = state.bookmarks.some((b) => b.url === cur.url);
    document.getElementById("btn-bookmark").classList.toggle("bookmarked", isBm);

    const shieldsBtn = document.getElementById("btn-shields");
    shieldsBtn.classList.toggle("disabled", !state.adblock.enabled || state.adblock.current_site_allowed);
    document.getElementById("shields-badge").textContent = String(state.adblock.current_tab_blocked || 0);

    // Barra de carregamento ultrafina (2px)
    const loadBar = document.getElementById("page-load-bar");
    if (loadBar) {
      const isLoadingNow = Boolean(cur && !cur.is_internal && cur.is_loading);
      if (isLoadingNow) {
        if (!loadBar.classList.contains("loading")) {
          loadBar.classList.remove("done");
          void loadBar.offsetWidth;
          loadBar.classList.add("loading");
        }
      } else if (loadBar.classList.contains("loading")) {
        loadBar.classList.remove("loading");
        loadBar.classList.add("done");
      }
    }
  }

  function renderBookmarksBar() {
    const bar = document.getElementById("bookmarks-bar");
    bar.classList.toggle("hidden", !state.settings.show_bookmarks_bar);
    const cur = activeTab();
    const chips = state.bookmarks
      .map((b) => {
        let domain = "";
        try { domain = new URL(b.url).hostname; } catch {}
        const fav = domain
          ? `<img src="https://www.google.com/s2/favicons?domain=${esc(domain)}&sz=32" onerror="this.style.display='none'" />`
          : "";
        return `<button class="bm-chip" data-url="${esc(b.url)}" title="${esc(b.url)} · ${esc(t("bm_chip_tip"))}">${fav}<span>${esc(b.title)}</span></button>`;
      })
      .join("");
    const addBtn =
      cur && !cur.is_internal
        ? `<button type="button" class="bm-chip bm-add-btn" id="bm-add-cur" title="${esc(t("save_tab_tip"))}">${icon("plus", 12)}<span>${esc(t("save_tab"))}</span></button>`
        : "";
    bar.innerHTML = (chips || `<span class="card-sub" style="padding:0 6px">${esc(t("bm_empty"))}</span>`) + addBtn;

    bar.querySelectorAll(".bm-chip[data-url]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const c = activeTab();
        if (c) send({ cmd: "navigate", tab_id: c.id, input: btn.dataset.url });
      });
      btn.addEventListener("auxclick", (e) => {
        if (e.button === 1) {
          e.preventDefault();
          send({ cmd: "new_tab", url: btn.dataset.url, incognito: false });
        }
      });
      btn.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        send({ cmd: "bookmark_delete", url: btn.dataset.url });
      });
    });

    const addCur = document.getElementById("bm-add-cur");
    if (addCur && cur) {
      addCur.addEventListener("click", () => send({ cmd: "bookmark_toggle", url: cur.url, title: cur.title }));
    }

    syncLayoutOffsets();
  }

  function renderDownloadIndicator() {
    const active = state.downloads.some((d) => d.status === "downloading" || d.status === "blocked_risk");
    document.getElementById("dl-indicator").classList.toggle("hidden", !active);
  }

  // ===== PÁGINAS INTERNAS =====
  function renderInternalPage(force = true) {
    const el = document.getElementById("internal-page");
    const cur = activeTab();
    if (!cur || !cur.is_internal) {
      el.innerHTML = "";
      state.lastRenderedInternalKey = "";
      return;
    }

    if (!force && cur.url === "aegis://newtab") {
      const searchInp = document.getElementById("nt-search-input");
      if (searchInp && document.activeElement === searchInp) {
        return;
      }
    }

    const key = `${cur.id}:${cur.url}:${cur.is_incognito}:${state.onboardingDone}:${state.settings.ui_language || "pt-BR"}`;
    if (!force && state.lastRenderedInternalKey === key && el.innerHTML !== "") {
      return;
    }
    state.lastRenderedInternalKey = key;

    if (cur.url === "aegis://history") {
      renderHistoryFullPage(el);
    } else if (cur.url === "aegis://downloads") {
      renderDownloadsFullPage(el);
    } else if (cur.url === "aegis://settings") {
      renderSettingsFullPage(el);
    } else if (cur.url.startsWith("aegis://blocked")) {
      renderBlockedSitePage(el, cur);
    } else if (cur.url.startsWith("aegis://error")) {
      renderErrorSitePage(el, cur);
    } else if (!state.onboardingDone && !cur.is_incognito) {
      renderOnboardingPage(el);
    } else {
      renderNewTabPage(el, cur.is_incognito);
    }
  }

  function renderBlockedSitePage(el, tab) {
    let blockedUrl = "";
    let reason = t("blocked_default_reason");
    try {
      const q = tab.url.includes("?") ? tab.url.slice(tab.url.indexOf("?") + 1) : "";
      const params = new URLSearchParams(q);
      blockedUrl = params.get("url") || "";
      if (params.get("reason") && (i18n ? i18n.getLang() === "pt-BR" : true)) reason = params.get("reason");
    } catch {}

    el.innerHTML = `
      <div class="blocked-wrap">
        <div class="blocked-icon">${icon("shield", 20)}</div>
        <div>
          <h1 style="font-size:20px;font-weight:500;margin:0 0 6px;color:var(--text-primary)">${esc(t("blocked_title"))}</h1>
          <p class="card-sub" style="margin:0;line-height:1.55">${esc(reason)}</p>
        </div>
        ${blockedUrl ? `<div class="blocked-url-box mono">${esc(blockedUrl)}</div>` : ""}
        <div class="blocked-actions">
          <button type="button" class="btn btn-primary" id="blocked-back">${esc(t("blocked_back"))}</button>
          ${
            blockedUrl
              ? `<button type="button" class="proceed-link" id="blocked-proceed">${esc(t("blocked_proceed"))}</button>`
              : ""
          }
        </div>
      </div>
    `;

    document.getElementById("blocked-back").addEventListener("click", () => {
      send({ cmd: "navigate", tab_id: tab.id, input: "aegis://newtab" });
    });
    const procBtn = document.getElementById("blocked-proceed");
    if (procBtn && blockedUrl) {
      procBtn.addEventListener("click", () => {
        send({ cmd: "proceed_blocked_url", tab_id: tab.id, url: blockedUrl });
      });
    }
  }

  function renderErrorSitePage(el, tab) {
    let failedUrl = "";
    let code = "AEGIS_ERRO_CONEXAO";
    let rawReason = "";
    try {
      const q = tab.url.includes("?") ? tab.url.slice(tab.url.indexOf("?") + 1) : "";
      const params = new URLSearchParams(q);
      failedUrl = params.get("url") || "";
      if (params.get("code")) code = params.get("code");
      if (params.get("reason")) rawReason = params.get("reason");
    } catch {}
    const reason = i18n ? i18n.translateErrorReason(code, rawReason) : (rawReason || t("err_default_reason"));

    let searchTerm = failedUrl;
    try {
      const u = new URL(failedUrl);
      searchTerm = u.hostname.replace(/^www\./, "") + (u.pathname && u.pathname !== "/" ? " " + u.pathname.replace(/\//g, " ").trim() : "");
    } catch {}
    searchTerm = searchTerm.trim();

    const engineLabel =
      state.settings.search_engine === "duckduckgo"
        ? "DuckDuckGo"
        : state.settings.search_engine === "brave"
        ? "Brave Search"
        : "Google";

    el.innerHTML = `
      <div class="error-wrap">
        <div class="error-top">
          <div class="error-brand">
            <img class="error-logo" src="${LOGO_URI}" alt="Aegis" />
            <span class="error-brand-name">Aegis Browser</span>
          </div>
          <span class="error-code-pill">${esc(code)}</span>
        </div>

        <div>
          <h1 style="font-size:21px;font-weight:500;margin:0 0 8px;color:var(--text-primary)">${esc(t("err_title"))}</h1>
          <p class="card-sub" style="margin:0;line-height:1.55;font-size:13.5px">${esc(reason)}</p>
        </div>

        ${failedUrl ? `<div class="blocked-url-box mono">${esc(failedUrl)}</div>` : ""}

        <ul class="error-tips">
          <li>${esc(t("err_tip_1"))}</li>
          <li>${esc(t("err_tip_2"))}</li>
          <li>${esc(t("err_tip_3"))}</li>
        </ul>

        <div class="error-actions">
          <div class="error-actions-left">
            ${failedUrl ? `<button type="button" class="btn btn-primary" id="err-retry">${icon("refreshCw", 14)}<span>${esc(t("err_retry"))}</span></button>` : ""}
            ${searchTerm ? `<button type="button" class="btn" id="err-search">${icon("search", 14)}<span>${esc(t("err_search_on", { engine: engineLabel }))}</span></button>` : ""}
          </div>
          <button type="button" class="proceed-link" id="err-home">${esc(t("err_home"))}</button>
        </div>
      </div>
    `;

    const retryBtn = document.getElementById("err-retry");
    if (retryBtn && failedUrl) {
      retryBtn.addEventListener("click", () => {
        send({ cmd: "navigate", tab_id: tab.id, input: failedUrl });
      });
    }
    const searchBtn = document.getElementById("err-search");
    if (searchBtn && searchTerm) {
      searchBtn.addEventListener("click", () => {
        // Garante que o termo vá para o buscador (não tente abrir como domínio de novo)
        const q = searchTerm.includes(" ") ? searchTerm : `${searchTerm} site`;
        send({ cmd: "navigate", tab_id: tab.id, input: q });
      });
    }
    document.getElementById("err-home").addEventListener("click", () => {
      send({ cmd: "navigate", tab_id: tab.id, input: "aegis://newtab" });
    });
  }

  function renderBrowserOptionsHtml(prefix) {
    if (!state.detectedBrowsers.length) {
      return `<div class="card-sub">${esc(t("ob_no_browsers"))}</div>`;
    }
    if (!state.selectedBrowserId || !state.detectedBrowsers.some((b) => b.id === state.selectedBrowserId)) {
      state.selectedBrowserId = state.detectedBrowsers[0].id;
    }
    return `
      <div class="browser-option-list">
        ${state.detectedBrowsers
          .map((b) => {
            const sel = b.id === state.selectedBrowserId;
            const caps = [b.has_bookmarks ? t("bookmarks") : null, b.has_history ? t("history") : null]
              .filter(Boolean)
              .join(" · ");
            return `
              <button type="button" class="browser-option ${sel ? "selected" : ""}" data-${prefix}-browser="${esc(b.id)}">
                <div style="display:flex;align-items:center;gap:12px;min-width:0">
                  <span class="browser-radio"></span>
                  <div class="list-main">
                    <div class="list-title">${esc(b.name)}</div>
                    <div class="list-sub">${esc(b.profile_label)}</div>
                  </div>
                </div>
                <span class="meta-tag">${esc(caps || t("detected"))}</span>
              </button>
            `;
          })
          .join("")}
      </div>
    `;
  }

  function renderOnboardingPage(el) {
    const hasBrowsers = state.detectedBrowsers.length > 0;
    const curLang = state.settings.ui_language || "pt-BR";
    const langOpts = (i18n ? i18n.LANGUAGES : [{ code: "pt-BR", label: "Português (Brasil)" }])
      .map((l) => `<option value="${esc(l.code)}" ${l.code === curLang ? "selected" : ""}>${esc(l.label)}</option>`)
      .join("");
    el.innerHTML = `
      <div class="onboarding-wrap">
        <div class="onboarding-head" style="justify-content:space-between;width:100%">
          <div style="display:flex;align-items:center;gap:14px">
            <img class="brand-logo-img" src="${LOGO_URI}" alt="Aegis" width="52" height="52" />
            <div>
              <h1>${esc(t("ob_title"))}</h1>
              <p class="newtab-subtitle">${esc(t("ob_sub"))}</p>
            </div>
          </div>
          <select id="ob-lang" class="input" style="width:176px" aria-label="${esc(t("lang_title"))}">${langOpts}</select>
        </div>

        <div class="card">
          <div class="card-row">
            <div>
              <div class="card-title">${esc(t("ob_import_title"))}</div>
              <div class="card-sub">${esc(t("ob_import_sub"))}</div>
            </div>
            <button type="button" class="btn btn-sm" id="ob-refresh">${icon("refreshCw", 13)}<span>${esc(t("refresh"))}</span></button>
          </div>

          ${renderBrowserOptionsHtml("ob")}

          ${
            hasBrowsers
              ? `
            <div class="divider"></div>
            <div class="check-row">
              <label class="check-label">
                <input type="checkbox" id="ob-chk-bm" checked />
                <span>${esc(t("bookmarks"))}</span>
              </label>
              <label class="check-label">
                <input type="checkbox" id="ob-chk-hist" checked />
                <span>${esc(t("hist_and_top"))}</span>
              </label>
            </div>
          `
              : ""
          }

          <div class="divider"></div>

          <div class="onboarding-actions">
            <div style="display:flex;gap:8px;align-items:center">
              ${hasBrowsers ? `<button type="button" class="btn btn-primary" id="ob-import-btn">${esc(t("ob_import_start"))}</button>` : ""}
              <button type="button" class="btn" id="ob-skip-btn">${esc(hasBrowsers ? t("ob_skip") : t("ob_start_now"))}</button>
            </div>
            <div>
              <input type="file" id="ob-html-file" accept=".html,.htm" class="hidden" />
              <button type="button" class="btn btn-sm" id="ob-html-btn">${esc(t("ob_import_html"))}</button>
            </div>
          </div>
        </div>

        <p class="card-sub">${esc(t("ob_footer"))}</p>
      </div>
    `;

    document.getElementById("ob-lang").addEventListener("change", (e) => {
      send({ cmd: "set_language", lang: e.target.value });
    });

    el.querySelectorAll("[data-ob-browser]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.selectedBrowserId = btn.dataset.obBrowser;
        renderOnboardingPage(el);
      });
    });

    document.getElementById("ob-refresh").addEventListener("click", () => send({ cmd: "refresh_detected_browsers" }));

    const impBtn = document.getElementById("ob-import-btn");
    if (impBtn) {
      impBtn.addEventListener("click", () => {
        const importBm = document.getElementById("ob-chk-bm").checked;
        const importHist = document.getElementById("ob-chk-hist").checked;
        if (!importBm && !importHist) {
          showToast("error", t("select_one_import"));
          return;
        }
        send({
          cmd: "import_from_browser",
          browser_id: state.selectedBrowserId,
          import_bookmarks: importBm,
          import_history: importHist,
          complete_onboarding: true,
        });
      });
    }

    document.getElementById("ob-skip-btn").addEventListener("click", () => send({ cmd: "complete_onboarding" }));

    const fileInput = document.getElementById("ob-html-file");
    document.getElementById("ob-html-btn").addEventListener("click", () => fileInput.click());
    fileInput.addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        send({ cmd: "import_bookmarks_html", html: String(reader.result || ""), complete_onboarding: true });
      };
      reader.readAsText(file);
    });
  }

  function renderNewTabPage(el, isIncognito) {
    const loc = fmtLocale();
    const now = new Date();
    const timeStr = now.toLocaleTimeString(loc, { hour: "2-digit", minute: "2-digit" });
    const dateStr = now.toLocaleDateString(loc, { weekday: "long", day: "numeric", month: "long" });
    const stats = state.adblock.stats;

    const sitesHtml = state.topSites.length
      ? state.topSites
          .map((s) => {
            const fav = `https://www.google.com/s2/favicons?domain=${esc(s.domain)}&sz=64`;
            const letter = (s.title || s.domain || "?")[0].toUpperCase();
            return `
              <div class="site-card" data-url="${esc(s.url)}" title="${esc(s.url)}">
                <div class="site-icon-box">
                  <img src="${fav}" onerror="this.outerHTML='<span>${esc(letter)}</span>'" />
                </div>
                <div class="site-info">
                  <span class="site-name">${esc(s.title)}</span>
                  <span class="site-domain">${esc(s.domain)}</span>
                </div>
                <button class="site-remove" data-rm="${esc(s.url)}" title="${esc(t("remove"))}" aria-label="${esc(t("remove"))}">${icon("x", 14)}</button>
              </div>
            `;
          })
          .join("")
      : `<div class="card"><span class="card-sub">${esc(t("recent_empty"))}</span></div>`;

    el.innerHTML = `
      <div class="newtab-wrap">
        <div class="newtab-top">
          <div class="newtab-brand">
            <div class="newtab-brand-row">
              <img class="brand-logo-img" src="${LOGO_URI}" alt="Aegis" width="32" height="32" />
              <h1>${esc(isIncognito ? t("incognito_title") : "Aegis")}</h1>
            </div>
            <p class="newtab-subtitle">${esc(
              isIncognito
                ? t("incognito_sub")
                : t("filters_active", { count: stats.rules_count.toLocaleString(loc) })
            )}</p>
          </div>
          <div class="clock-box">
            <div class="clock-time" id="nt-clock">${timeStr}</div>
            <div class="clock-date">${dateStr}</div>
          </div>
        </div>

        ${
          isIncognito
            ? `<div class="incognito-strip">${icon("eyeOff", 16)}<span>${t("incognito_banner")}</span></div>`
            : ""
        }

        <form id="nt-search-form" class="newtab-search">
          <span class="newtab-search-icon">${icon("search", 16)}</span>
          <input id="nt-search-input" type="text" autocomplete="off" spellcheck="false" placeholder="${esc(t("omnibox_ph"))}" autofocus />
          <select id="nt-engine" class="engine-select" aria-label="${esc(t("search_engine_aria"))}">
            <option value="google" ${state.settings.search_engine === "google" ? "selected" : ""}>Google</option>
            <option value="duckduckgo" ${state.settings.search_engine === "duckduckgo" ? "selected" : ""}>DuckDuckGo</option>
            <option value="brave" ${state.settings.search_engine === "brave" ? "selected" : ""}>Brave Search</option>
          </select>
          <button type="submit" class="btn btn-primary">${esc(t("search_btn"))}</button>
        </form>

        <div class="stats-grid">
          <div class="stat-card">
            <span class="stat-label">${esc(t("stat_blocked"))}</span>
            <span class="stat-value accent">${stats.total_blocked.toLocaleString(loc)}</span>
            <span class="stat-meta">${esc(state.adblock.enabled ? t("shield_on") : t("shield_off"))}</span>
          </div>
          <div class="stat-card">
            <span class="stat-label">${esc(t("stat_bandwidth"))}</span>
            <span class="stat-value">${formatBytes(stats.bytes_saved_est)}</span>
            <span class="stat-meta">${esc(t("stat_bandwidth_meta"))}</span>
          </div>
          <div class="stat-card">
            <span class="stat-label">${esc(t("stat_time"))}</span>
            <span class="stat-value">${formatTimeSaved(stats.time_saved_ms_est)}</span>
            <span class="stat-meta">${esc(t("stat_time_meta"))}</span>
          </div>
        </div>

        <section class="sites-section">
          <div class="sites-section-head">
            <span class="card-title">${esc(t("recent_sites"))}</span>
            <span class="card-sub mono">${state.topSites.length}</span>
          </div>
          <div class="sites-grid">${sitesHtml}</div>
        </section>

        <div class="shortcuts-strip">
          <span class="shortcut-pair"><kbd class="kbd">Ctrl K</kbd><span>${esc(t("sc_commands"))}</span></span>
          <span class="shortcut-pair"><kbd class="kbd">Shift Clique</kbd><span>${esc(t("sc_split"))}</span></span>
          <span class="shortcut-pair"><kbd class="kbd">Ctrl Shift S</kbd><span>${esc(t("sc_screenshot"))}</span></span>
          <span class="shortcut-pair"><kbd class="kbd">Ctrl F</kbd><span>${esc(t("sc_find"))}</span></span>
          <span class="shortcut-pair"><kbd class="kbd">F11</kbd><span>${esc(t("sc_fullscreen"))}</span></span>
        </div>
      </div>
    `;

    document.getElementById("nt-engine").addEventListener("change", (e) => {
      state.settings.search_engine = e.target.value;
      send({ cmd: "set_search_engine", engine: e.target.value });
    });

    document.getElementById("nt-search-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const val = document.getElementById("nt-search-input").value.trim();
      const cur = activeTab();
      if (val && cur) send({ cmd: "navigate", tab_id: cur.id, input: val });
    });

    el.querySelectorAll(".site-card").forEach((card) => {
      card.addEventListener("click", (e) => {
        if (e.target.closest(".site-remove")) return;
        const cur = activeTab();
        if (cur) send({ cmd: "navigate", tab_id: cur.id, input: card.dataset.url });
      });
    });

    el.querySelectorAll(".site-remove").forEach((btn) => {
      btn.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ cmd: "top_site_remove", url: btn.dataset.rm });
      });
    });
  }

  function renderHistoryFullPage(el) {
    const q = state.historyFilter.toLowerCase();
    const filtered = state.history.filter(
      (h) => !q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q)
    );

    el.innerHTML = `
      <div class="page-wrap">
        <div class="page-header">
          <h1 class="page-title">${esc(t("history"))}</h1>
          <div style="display:flex;gap:8px">
            <button class="btn btn-sm" id="hp-clear-hour">${esc(t("range_1h"))}</button>
            <button class="btn btn-sm" id="hp-clear-day">${esc(t("today"))}</button>
            <button class="btn btn-sm btn-danger" id="hp-clear-all">${esc(t("clear_all"))}</button>
          </div>
        </div>
        <input id="hp-search" class="input" value="${esc(state.historyFilter)}" placeholder="${esc(t("filter_history"))}" />
        <div class="list-stack">
          ${
            filtered.length === 0
              ? `<div class="card"><span class="card-sub">${esc(t("no_records"))}</span></div>`
              : filtered
                  .slice(0, 150)
                  .map(
                    (h) => `
              <div class="list-item">
                <div class="list-main" data-open="${esc(h.url)}">
                  <div class="list-title">${esc(h.title)}</div>
                  <div class="list-sub mono">${esc(h.visited_at)} — ${esc(h.url)}</div>
                </div>
                <button class="icon-btn icon-btn-sm" data-del="${esc(h.id)}" title="${esc(t("remove"))}">${icon("x", 14)}</button>
              </div>
            `
                  )
                  .join("")
          }
        </div>
      </div>
    `;

    document.getElementById("hp-search").addEventListener("input", (e) => {
      state.historyFilter = e.target.value;
      renderHistoryFullPage(el);
    });
    document.getElementById("hp-clear-hour").addEventListener("click", () => send({ cmd: "history_clear", scope: "hour" }));
    document.getElementById("hp-clear-day").addEventListener("click", () => send({ cmd: "history_clear", scope: "day" }));
    document.getElementById("hp-clear-all").addEventListener("click", () => send({ cmd: "history_clear", scope: "all" }));

    el.querySelectorAll("[data-open]").forEach((row) => {
      row.addEventListener("click", () => {
        const cur = activeTab();
        if (cur) send({ cmd: "navigate", tab_id: cur.id, input: row.dataset.open });
      });
    });
    el.querySelectorAll("[data-del]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "history_delete", id: btn.dataset.del }));
    });
  }

  function renderDownloadsFullPage(el) {
    el.innerHTML = `
      <div class="page-wrap">
        <div class="page-header">
          <h1 class="page-title">${esc(t("downloads"))}</h1>
          <button class="btn btn-sm" id="dp-clear">${esc(t("clear_completed"))}</button>
        </div>
        <div class="card">
          <div class="card-row">
            <span class="card-title">${esc(t("segmented_dl"))}</span>
            <span class="meta-tag">${esc(t("parallel_conns", { n: state.settings.download_threads }))}</span>
          </div>
          <div class="card-sub">${esc(t("dl_desc"))}</div>
          <form id="dp-form" style="display:flex;gap:8px">
            <input id="dp-url" class="input" placeholder="${esc(t("dl_url_ph"))}" />
            <button type="submit" class="btn btn-primary">${esc(t("download_btn"))}</button>
          </form>
        </div>
        <div class="list-stack" id="dp-list">${renderDownloadCardsHtml()}</div>
      </div>
    `;

    document.getElementById("dp-clear").addEventListener("click", () => send({ cmd: "download_clear_completed" }));
    document.getElementById("dp-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const url = document.getElementById("dp-url").value.trim();
      if (url) {
        send({ cmd: "download_start_url", url, threads: state.settings.download_threads });
        document.getElementById("dp-url").value = "";
      }
    });
    bindDownloadActions(el);
  }

  function renderSettingsFullPage(el) {
    const s = state.settings;
    const curLang = s.ui_language || "pt-BR";
    const langOpts = (i18n ? i18n.LANGUAGES : [{ code: "pt-BR", label: "Português (Brasil)" }])
      .map((l) => `<option value="${esc(l.code)}" ${l.code === curLang ? "selected" : ""}>${esc(l.label)}</option>`)
      .join("");
    const accents = [
      { id: "emerald", label: t("accent_emerald"), hex: "#34b37e" },
      { id: "cobalt", label: t("accent_cobalt"), hex: "#4c8bf5" },
      { id: "copper", label: t("accent_copper"), hex: "#e56b2f" },
      { id: "neutral", label: t("accent_neutral"), hex: "#9ca3af" },
    ];

    el.innerHTML = `
      <div class="page-wrap">
        <div class="page-header">
          <h1 class="page-title">${esc(t("settings"))}</h1>
          <button id="set-save" class="btn btn-primary">${esc(t("save_changes"))}</button>
        </div>

        <div class="card">
          <div class="card-title">${esc(t("appearance_title"))}</div>
          <div class="divider"></div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("lang_title"))}</div>
              <div class="card-sub">${esc(t("lang_sub"))}</div>
            </div>
            <select id="set-lang" class="input" style="width:200px">${langOpts}</select>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("theme_title"))}</div>
              <div class="card-sub">${esc(t("theme_sub"))}</div>
            </div>
            <select id="set-theme" class="input" style="width:184px">
              <option value="dark" ${s.theme === "dark" ? "selected" : ""}>${esc(t("theme_dark"))}</option>
              <option value="light" ${s.theme === "light" ? "selected" : ""}>${esc(t("theme_light"))}</option>
            </select>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("accent_title"))}</div>
              <div class="card-sub">${esc(t("accent_sub"))}</div>
            </div>
            <div class="swatch-row">
              ${accents
                .map(
                  (a) => `
                <button type="button" class="swatch-btn ${s.accent_color === a.id ? "selected" : ""}" data-accent="${a.id}">
                  <span class="swatch-dot" style="background-color:${a.hex}"></span>
                  <span>${esc(a.label)}</span>
                </button>
              `
                )
                .join("")}
            </div>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("vtabs_title"))}</div>
              <div class="card-sub">${esc(t("vtabs_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-vtabs" ${s.vertical_tabs ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("bmbar_title"))}</div>
              <div class="card-sub">${esc(t("bmbar_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-bm" ${s.show_bookmarks_bar ? "checked" : ""} /><span class="slider"></span></label>
          </div>
        </div>

        <div class="card">
          <div class="card-row">
            <div>
              <div class="card-title">${esc(t("set_imp_title"))}</div>
              <div class="card-sub">${esc(t("set_imp_sub"))}</div>
            </div>
            <button type="button" class="btn btn-sm" id="set-imp-refresh">${icon("refreshCw", 13)}<span>${esc(t("refresh"))}</span></button>
          </div>
          <div class="divider"></div>
          ${renderBrowserOptionsHtml("set")}
          ${
            state.detectedBrowsers.length
              ? `
            <div class="check-row">
              <label class="check-label"><input type="checkbox" id="set-imp-bm" checked /><span>${esc(t("bookmarks"))}</span></label>
              <label class="check-label"><input type="checkbox" id="set-imp-hist" checked /><span>${esc(t("hist_and_top"))}</span></label>
            </div>
          `
              : ""
          }
          ${
            state.lastImportSummary
              ? `<div class="import-summary-banner">${esc(t("last_import", { src: state.lastImportSummary.source_name, bm: state.lastImportSummary.bookmarks_imported, hist: state.lastImportSummary.history_imported }))}</div>`
              : ""
          }
          <div class="onboarding-actions">
            ${state.detectedBrowsers.length ? `<button type="button" class="btn btn-primary" id="set-imp-run">${esc(t("import_now"))}</button>` : `<span></span>`}
            <div>
              <input type="file" id="set-imp-html-file" accept=".html,.htm" class="hidden" />
              <button type="button" class="btn btn-sm" id="set-imp-html-btn">${esc(t("import_html_bm"))}</button>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-title">${esc(t("workspaces_title"))}</div>
          <div class="divider"></div>
          <form id="ws-create-form" style="display:flex;gap:8px">
            <input id="ws-new-name" class="input" placeholder="${esc(t("ws_new_ph"))}" />
            <button type="submit" class="btn btn-sm">${esc(t("ws_create"))}</button>
          </form>
          <div class="list-stack">
            ${state.workspaces
              .map(
                (w) => `
              <div class="list-item">
                <span class="list-title">${esc(wsName(w))}</span>
                ${w.id === "default" ? `<span class="meta-tag">${esc(t("ws_default_tag"))}</span>` : `<button type="button" class="icon-btn icon-btn-sm" data-ws-del="${esc(w.id)}" title="${esc(t("ws_remove"))}">${icon("x", 14)}</button>`}
              </div>
            `
              )
              .join("")}
          </div>
        </div>

        <div class="card">
          <div class="card-title">${esc(t("privacy_title"))}</div>
          <div class="divider"></div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("cookies_title"))}</div>
              <div class="card-sub">${esc(t("cookies_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-cookies" ${s.block_cookie_banners ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("strip_title"))}</div>
              <div class="card-sub">${esc(t("strip_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-strip-url" ${s.strip_tracking_params ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("cosmetic_title"))}</div>
              <div class="card-sub">${esc(t("cosmetic_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-cosmetic" ${s.cosmetic_filtering ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("sb_title"))}</div>
              <div class="card-sub">${esc(t("sb_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-sponsorblock" ${s.sponsorblock_enabled ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="divider"></div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("clear_data_title"))}</div>
              <div class="card-sub">${esc(t("clear_data_sub"))}</div>
            </div>
            <button type="button" class="btn" id="set-open-clear-data">${esc(t("clear_cache_btn"))}</button>
          </div>
        </div>

        <div class="card">
          <div class="card-title">${esc(t("perms_title"))}</div>
          <div class="card-sub">${esc(t("perms_sub"))}</div>
          <div class="divider"></div>
          ${
            Object.keys(state.sitePermissions || {}).length === 0
              ? `<div class="card-sub">${esc(t("perms_empty"))}</div>`
              : `<div class="list-stack">${Object.entries(state.sitePermissions)
                  .map(([dom, p]) => {
                    const fmt = (lbl, v) => (v && v !== "ask" ? `${lbl}: ${v === "allow" ? t("perm_allow") : t("perm_deny")}` : "");
                    const summary = [
                      fmt(t("perm_notif_short"), p.notifications),
                      fmt(t("perm_cam"), p.camera),
                      fmt(t("perm_mic_short"), p.microphone),
                      fmt(t("perm_geo_short"), p.geolocation),
                    ]
                      .filter(Boolean)
                      .join(" · ");
                    return `
                      <div class="list-item">
                        <div class="list-main">
                          <div class="list-title mono">${esc(dom)}</div>
                          <div class="list-sub">${esc(summary || t("ws_default_tag"))}</div>
                        </div>
                        <button type="button" class="btn btn-sm" data-perm-clear="${esc(dom)}">${esc(t("restore"))}</button>
                      </div>
                    `;
                  })
                  .join("")}</div>`
          }
        </div>

        <div class="card">
          <div class="card-title">${esc(t("backup_title"))}</div>
          <div class="card-sub">${esc(t("backup_sub"))}</div>
          <div class="divider"></div>
          <div style="display:flex;gap:8px;flex-wrap:wrap">
            <button type="button" class="btn btn-primary" id="set-backup-export">${esc(t("export_backup"))}</button>
            <input type="file" id="set-backup-file" accept=".json" class="hidden" />
            <button type="button" class="btn" id="set-backup-import">${esc(t("restore_backup"))}</button>
          </div>
        </div>

        <div class="card">
          <div class="card-row">
            <div>
              <div class="card-title">${esc(t("updates_title"))}</div>
              <div class="card-sub mono">${esc(t("installed_ver", { ver: state.appVersion || "1.4.2" }))}${state.updateStatus.last_checked ? ` · ${esc(t("last_checked", { at: state.updateStatus.last_checked }))}` : ""}</div>
            </div>
            <button type="button" class="btn btn-sm" id="set-upd-check" ${state.updateStatus.checking ? "disabled" : ""}>${esc(state.updateStatus.checking ? t("checking") : t("check_now"))}</button>
          </div>
          <div class="divider"></div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("upd_auto_title"))}</div>
              <div class="card-sub">${esc(t("upd_auto_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-upd-auto" ${s.auto_check_updates ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div style="display:flex;flex-direction:column;gap:8px">
            <span class="card-sub">${esc(t("upd_url_label"))}</span>
            <input id="set-upd-url" class="input mono" placeholder="https://api.github.com/repos/pedronobertobezzera-gif/aegis-browser/releases/latest" value="${esc(s.update_manifest_url || "")}" />
          </div>
          ${
            state.updateStatus.update_available
              ? `
            <div class="import-summary-banner" style="display:flex;align-items:center;justify-content:space-between;gap:12px">
              <span>${esc(t("upd_available", { ver: state.updateStatus.latest_version || "" }))}</span>
              <button type="button" class="btn btn-sm btn-primary" id="set-upd-install" ${state.updateStatus.downloading ? "disabled" : ""}>${esc(state.updateStatus.downloading ? t("downloading") : t("dl_and_update"))}</button>
            </div>
          `
              : state.updateStatus.error
              ? `<div class="card-sub">${esc(state.updateStatus.error)}</div>`
              : state.updateStatus.latest_version
              ? `<div class="card-sub">${esc(t("up_to_date", { ver: state.updateStatus.latest_version }))}</div>`
              : ""
          }
        </div>

        <div class="card">
          <div class="card-title">${esc(t("browsing_title"))}</div>
          <div class="divider"></div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("default_browser_title"))}</div>
              <div class="card-sub">${esc(t("default_browser_sub"))}</div>
            </div>
            <button type="button" class="btn btn-primary" id="set-default-browser">${esc(t("set_default_btn"))}</button>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("engine_title"))}</div>
              <div class="card-sub">${esc(t("engine_sub"))}</div>
            </div>
            <select id="set-engine" class="input" style="width:184px">
              <option value="google" ${s.search_engine === "google" ? "selected" : ""}>Google</option>
              <option value="duckduckgo" ${s.search_engine === "duckduckgo" ? "selected" : ""}>DuckDuckGo</option>
              <option value="brave" ${s.search_engine === "brave" ? "selected" : ""}>Brave Search</option>
            </select>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("restore_sess_title"))}</div>
              <div class="card-sub">${esc(t("restore_sess_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-restore" ${s.restore_session ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("mem_saver_title"))}</div>
              <div class="card-sub">${esc(t("mem_saver_sub"))}</div>
            </div>
            <input id="set-suspend" type="number" min="0" max="3600" class="input mono" style="width:112px" value="${s.auto_suspend_secs}" />
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("accel_dl_title"))}</div>
              <div class="card-sub">${esc(t("accel_dl_sub"))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-accel-dl" ${s.accelerated_downloads ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          <div class="card-row">
            <div>
              <div class="list-title">${esc(t("threads_title"))}</div>
              <div class="card-sub">${esc(t("threads_sub"))}</div>
            </div>
            <input id="set-threads" type="number" min="1" max="12" class="input mono" style="width:112px" value="${s.download_threads}" />
          </div>
          <div style="display:flex;flex-direction:column;gap:8px">
            <span class="card-sub">${esc(t("dl_dir_label"))}</span>
            <input id="set-dldir" class="input mono" value="${esc(s.download_dir)}" />
          </div>
        </div>
      </div>
    `;

    // Idioma (troca instantânea em tempo real)
    document.getElementById("set-lang").addEventListener("change", (e) => {
      send({ cmd: "set_language", lang: e.target.value });
    });

    // Importação
    el.querySelectorAll("[data-set-browser]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.selectedBrowserId = btn.dataset.setBrowser;
        renderSettingsFullPage(el);
      });
    });
    document.getElementById("set-imp-refresh").addEventListener("click", () => send({ cmd: "refresh_detected_browsers" }));
    const setImpRun = document.getElementById("set-imp-run");
    if (setImpRun) {
      setImpRun.addEventListener("click", () => {
        const importBm = document.getElementById("set-imp-bm").checked;
        const importHist = document.getElementById("set-imp-hist").checked;
        if (!importBm && !importHist) {
          showToast("error", t("select_one_import"));
          return;
        }
        send({
          cmd: "import_from_browser",
          browser_id: state.selectedBrowserId,
          import_bookmarks: importBm,
          import_history: importHist,
          complete_onboarding: false,
        });
      });
    }
    const setHtmlFile = document.getElementById("set-imp-html-file");
    document.getElementById("set-imp-html-btn").addEventListener("click", () => setHtmlFile.click());
    setHtmlFile.addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => send({ cmd: "import_bookmarks_html", html: String(reader.result || ""), complete_onboarding: false });
      reader.readAsText(file);
    });

    // Workspaces
    document.getElementById("ws-create-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const name = document.getElementById("ws-new-name").value.trim();
      if (name) {
        send({ cmd: "create_workspace", name });
        document.getElementById("ws-new-name").value = "";
      }
    });
    el.querySelectorAll("[data-ws-del]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "delete_workspace", id: btn.dataset.wsDel }));
    });

    document.getElementById("set-theme").addEventListener("change", (e) => {
      send({ cmd: "set_theme", theme: e.target.value, accent_color: state.settings.accent_color });
    });
    el.querySelectorAll("[data-accent]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "set_theme", theme: state.settings.theme, accent_color: btn.dataset.accent }));
    });
    document.getElementById("set-vtabs").addEventListener("change", (e) => {
      send({ cmd: "set_vertical_tabs", enabled: e.target.checked });
    });

    document.getElementById("set-save").addEventListener("click", () => {
      const updated = {
        ...state.settings,
        ui_language: document.getElementById("set-lang").value,
        theme: document.getElementById("set-theme").value,
        vertical_tabs: document.getElementById("set-vtabs").checked,
        search_engine: document.getElementById("set-engine").value,
        show_bookmarks_bar: document.getElementById("set-bm").checked,
        restore_session: document.getElementById("set-restore").checked,
        auto_suspend_secs: Math.max(0, parseInt(document.getElementById("set-suspend").value || "180", 10)),
        accelerated_downloads: document.getElementById("set-accel-dl").checked,
        download_threads: Math.min(12, Math.max(1, parseInt(document.getElementById("set-threads").value || "8", 10))),
        download_dir: document.getElementById("set-dldir").value.trim() || state.settings.download_dir,
        cosmetic_filtering: document.getElementById("set-cosmetic").checked,
        block_cookie_banners: document.getElementById("set-cookies").checked,
        strip_tracking_params: document.getElementById("set-strip-url").checked,
        sponsorblock_enabled: document.getElementById("set-sponsorblock").checked,
        auto_check_updates: document.getElementById("set-upd-auto").checked,
        update_manifest_url: document.getElementById("set-upd-url").value.trim(),
      };
      send({ cmd: "settings_save", settings: updated });
    });

    // Permissões de sites (restaurar)
    el.querySelectorAll("[data-perm-clear]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "clear_site_permissions", domain: btn.dataset.permClear }));
    });

    // Definir como navegador padrão
    const defBtn = document.getElementById("set-default-browser");
    if (defBtn) {
      defBtn.addEventListener("click", () => send({ cmd: "open_default_browser_settings" }));
    }
    const clrDataBtn = document.getElementById("set-open-clear-data");
    if (clrDataBtn) {
      clrDataBtn.addEventListener("click", () => setClearDataModalOpen(true));
    }

    // Backup / Restauração
    document.getElementById("set-backup-export").addEventListener("click", () => send({ cmd: "export_backup" }));
    const bkFile = document.getElementById("set-backup-file");
    document.getElementById("set-backup-import").addEventListener("click", () => bkFile.click());
    bkFile.addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => send({ cmd: "import_backup", json: String(reader.result || "") });
      reader.readAsText(file);
    });

    // Atualizações
    document.getElementById("set-upd-check").addEventListener("click", () => {
      const urlVal = document.getElementById("set-upd-url").value.trim();
      if (urlVal !== (state.settings.update_manifest_url || "")) {
        send({ cmd: "settings_save", settings: { ...state.settings, update_manifest_url: urlVal } });
      }
      send({ cmd: "check_for_updates" });
    });
    const instBtn = document.getElementById("set-upd-install");
    if (instBtn) {
      instBtn.addEventListener("click", () => send({ cmd: "install_update" }));
    }
  }

  // ===== PAINÉIS LATERAIS (360px) =====
  function renderSidebar() {
    const aside = document.getElementById("sidebar");
    if (!state.sidebar) {
      aside.classList.add("hidden");
      aside.innerHTML = "";
      return;
    }
    aside.classList.remove("hidden");

    if (state.sidebar === "shields") renderShieldsSidebar(aside);
    else if (state.sidebar === "passwords") renderPasswordsSidebar(aside);
    else if (state.sidebar === "notes") renderNotesSidebar(aside);
    else if (state.sidebar === "downloads") renderDownloadsSidebar(aside);
    else if (state.sidebar === "history") renderHistorySidebar(aside);
    else if (state.sidebar === "settings") {
      const cur = activeTab();
      if (cur) send({ cmd: "navigate", tab_id: cur.id, input: "aegis://settings" });
      toggleSidebar(null);
    }
  }

  function renderNotesSidebar(aside) {
    const cur = activeTab();
    aside.innerHTML = `
      <div class="sidebar-header">
        <div class="sidebar-title">${icon("note", 16)}<span>${esc(t("notes_tip"))}</span></div>
        <button class="icon-btn icon-btn-sm" id="sb-close" aria-label="${esc(t("close"))}">${icon("x", 16)}</button>
      </div>
      <div class="sidebar-body">
        <div style="display:flex;gap:8px">
          ${cur && !cur.is_internal ? `<button class="btn btn-sm btn-block" id="notes-insert-url">${esc(t("notes_insert_url"))}</button>` : ""}
          <button class="btn btn-sm" id="notes-copy">${esc(t("copy"))}</button>
        </div>
        <textarea id="notes-textarea" class="notes-area" placeholder="${esc(t("notes_ph"))}">${esc(state.notes)}</textarea>
      </div>
    `;

    document.getElementById("sb-close").addEventListener("click", () => toggleSidebar(null));
    const ta = document.getElementById("notes-textarea");
    ta.addEventListener("input", () => {
      state.notes = ta.value;
      clearTimeout(notesSaveTimer);
      notesSaveTimer = setTimeout(() => send({ cmd: "save_notes", text: state.notes }), 350);
    });
    const insBtn = document.getElementById("notes-insert-url");
    if (insBtn && cur) {
      insBtn.addEventListener("click", () => {
        const line = `${cur.title} — ${cur.url}\n`;
        ta.value = (ta.value ? ta.value.trimEnd() + "\n" : "") + line;
        state.notes = ta.value;
        send({ cmd: "save_notes", text: state.notes });
      });
    }
    document.getElementById("notes-copy").addEventListener("click", () => {
      if (navigator.clipboard) navigator.clipboard.writeText(ta.value);
      showToast("info", t("notes_copied"));
    });
  }

  function renderPasswordsSidebar(aside) {
    const cur = activeTab();
    const curDom = state.adblock.current_domain || "";
    const q = (state.passwordFilter || "").trim().toLowerCase();

    const filtered = state.passwords
      .filter(
        (p) =>
          !q ||
          p.domain.toLowerCase().includes(q) ||
          p.username.toLowerCase().includes(q)
      )
      .sort((a, b) => {
        const am = curDom && a.domain === curDom ? 1 : 0;
        const bm = curDom && b.domain === curDom ? 1 : 0;
        return bm - am;
      });

    aside.innerHTML = `
      <div class="sidebar-header">
        <div class="sidebar-title">${icon("key", 16)}<span>${esc(t("passwords_tip"))}</span></div>
        <button class="icon-btn icon-btn-sm" id="sb-close" aria-label="${esc(t("close"))}">${icon("x", 16)}</button>
      </div>
      <div class="sidebar-body">
        <div class="card">
          <div class="card-row">
            <span class="card-title">${esc(t("pw_add_title"))}</span>
            <span class="meta-tag">DPAPI</span>
          </div>
          <form id="pw-add-form" style="display:flex;flex-direction:column;gap:8px">
            <input id="pw-domain" class="input mono" placeholder="${esc(t("pw_domain_ph"))}" value="${esc(curDom)}" />
            <input id="pw-user" class="input" placeholder="${esc(t("pw_user_ph"))}" />
            <input id="pw-pass" class="input" type="password" placeholder="${esc(t("password"))}" />
            <button type="submit" class="btn btn-primary btn-block">${esc(t("pw_save_enc"))}</button>
          </form>
        </div>

        <div style="display:flex;gap:8px;align-items:center">
          <input id="pw-search" class="input" placeholder="${esc(t("pw_filter_ph"))}" value="${esc(state.passwordFilter || "")}" />
          <input type="file" id="pw-csv-file" accept=".csv" class="hidden" />
          <button type="button" class="btn btn-sm" id="pw-csv-btn" title="${esc(t("pw_csv_tip"))}">CSV</button>
        </div>

        <div class="list-stack">
          ${
            filtered.length === 0
              ? `<div class="card"><span class="card-sub">${esc(t("pw_empty", { q: q ? t("pw_empty_q") : "" }))}</span></div>`
              : filtered
                  .map((p) => {
                    const isMatch = Boolean(curDom && p.domain === curDom);
                    const revealed = state.revealedPassIds.has(p.id);
                    return `
                  <div class="pass-card ${isMatch ? "match" : ""}">
                    <div class="card-row">
                      <div class="list-main">
                        <div class="list-title mono">${esc(p.domain)}</div>
                        <div class="list-sub">${esc(p.username)}</div>
                      </div>
                      ${isMatch && cur && !cur.is_internal ? `<button type="button" class="btn btn-sm btn-primary" data-pw-fill="${esc(p.id)}">${esc(t("pw_fill"))}</button>` : ""}
                    </div>
                    <div class="pass-secret-row">
                      <span class="mono">${revealed ? esc(p.password) : "••••••••••••"}</span>
                      <div style="display:flex;gap:4px">
                        <button type="button" class="icon-btn icon-btn-sm" data-pw-eye="${esc(p.id)}" title="${esc(revealed ? t("hide") : t("show"))}">${icon(revealed ? "eyeOff" : "eye", 14)}</button>
                        <button type="button" class="icon-btn icon-btn-sm" data-pw-copy="${esc(p.id)}" title="${esc(t("copy_pass"))}">${icon("copy", 14)}</button>
                        <button type="button" class="icon-btn icon-btn-sm" data-pw-del="${esc(p.id)}" title="${esc(t("delete"))}">${icon("x", 14)}</button>
                      </div>
                    </div>
                  </div>
                `;
                  })
                  .join("")
          }
        </div>
      </div>
    `;

    document.getElementById("sb-close").addEventListener("click", () => toggleSidebar(null));
    document.getElementById("pw-add-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const domain = document.getElementById("pw-domain").value.trim();
      const username = document.getElementById("pw-user").value.trim();
      const password = document.getElementById("pw-pass").value;
      if (!domain || !username || !password) {
        showToast("error", t("pw_fill_req"));
        return;
      }
      send({
        cmd: "password_save",
        domain,
        url: cur && !cur.is_internal ? cur.url : `https://${domain}`,
        username,
        password,
      });
    });

    const searchEl = document.getElementById("pw-search");
    searchEl.addEventListener("input", (e) => {
      state.passwordFilter = e.target.value;
      renderPasswordsSidebar(aside);
      const next = document.getElementById("pw-search");
      if (next) {
        next.focus();
        next.setSelectionRange(next.value.length, next.value.length);
      }
    });

    const csvFile = document.getElementById("pw-csv-file");
    document.getElementById("pw-csv-btn").addEventListener("click", () => csvFile.click());
    csvFile.addEventListener("change", (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => send({ cmd: "password_import_csv", csv: String(reader.result || "") });
      reader.readAsText(file);
    });

    aside.querySelectorAll("[data-pw-fill]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const entry = state.passwords.find((x) => x.id === btn.dataset.pwFill);
        if (entry && cur && !cur.is_internal) {
          send({ cmd: "password_fill_on_tab", tab_id: cur.id, username: entry.username, password: entry.password });
          toggleSidebar(null);
        }
      });
    });
    aside.querySelectorAll("[data-pw-eye]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const id = btn.dataset.pwEye;
        if (state.revealedPassIds.has(id)) state.revealedPassIds.delete(id);
        else state.revealedPassIds.add(id);
        renderPasswordsSidebar(aside);
      });
    });
    aside.querySelectorAll("[data-pw-copy]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const entry = state.passwords.find((x) => x.id === btn.dataset.pwCopy);
        if (entry && navigator.clipboard) {
          navigator.clipboard.writeText(entry.password);
          showToast("info", t("pw_copied"));
        }
      });
    });
    aside.querySelectorAll("[data-pw-del]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "password_delete", id: btn.dataset.pwDel }));
    });
  }

  function renderShieldsSidebar(aside) {
    const ab = state.adblock;
    const dom = ab.current_domain;
    const loc = fmtLocale();
    const isDarkSite = Boolean(dom && state.darkSites.includes(dom));
    const perms = (dom && state.sitePermissions && state.sitePermissions[dom]) || {
      notifications: "ask",
      camera: "ask",
      microphone: "ask",
      geolocation: "ask",
    };

    const permSelect = (kind, val) => `
      <select class="input" data-perm-kind="${kind}">
        <option value="ask" ${val === "ask" ? "selected" : ""}>${esc(t("perm_ask"))}</option>
        <option value="allow" ${val === "allow" ? "selected" : ""}>${esc(t("perm_allow"))}</option>
        <option value="deny" ${val === "deny" ? "selected" : ""}>${esc(t("perm_deny"))}</option>
      </select>
    `;

    aside.innerHTML = `
      <div class="sidebar-header">
        <div class="sidebar-title">${icon("shield", 16)}<span>${esc(t("shields_title"))}</span></div>
        <button class="icon-btn icon-btn-sm" id="sb-close" aria-label="${esc(t("close"))}">${icon("x", 16)}</button>
      </div>
      <div class="sidebar-body">
        <div class="card">
          <div class="card-row">
            <div>
              <div class="card-title">${esc(t("global_protection"))}</div>
              <div class="card-sub mono">${esc(t("rules_active", { count: ab.stats.rules_count.toLocaleString(loc) }))}</div>
            </div>
            <label class="switch"><input type="checkbox" id="ab-global" ${ab.enabled ? "checked" : ""} /><span class="slider"></span></label>
          </div>
          ${
            dom
              ? `
            <div class="divider"></div>
            <div class="card-row">
              <div>
                <div class="list-title mono">${esc(dom)}</div>
                <div class="card-sub">${esc(t("tab_blocks", { count: ab.current_tab_blocked }))}</div>
              </div>
              <label class="switch"><input type="checkbox" id="ab-site" ${!ab.current_site_allowed ? "checked" : ""} /><span class="slider"></span></label>
            </div>
            <div class="card-row">
              <div>
                <div class="list-title">${esc(t("site_dark_tip"))}</div>
                <div class="card-sub">${esc(t("site_dark_sub"))}</div>
              </div>
              <label class="switch"><input type="checkbox" id="ab-site-dark" ${isDarkSite ? "checked" : ""} /><span class="slider"></span></label>
            </div>
          `
              : ""
          }
        </div>

        ${
          dom
            ? `
          <div class="card">
            <div class="card-title">${esc(t("perms_on", { dom }))}</div>
            <div class="card-sub">${esc(t("perms_default_sub"))}</div>
            <div class="divider"></div>
            <div class="perm-grid">
              <div class="perm-row"><span class="list-title">${esc(t("perm_notif"))}</span>${permSelect("notifications", perms.notifications)}</div>
              <div class="perm-row"><span class="list-title">${esc(t("perm_cam"))}</span>${permSelect("camera", perms.camera)}</div>
              <div class="perm-row"><span class="list-title">${esc(t("perm_mic"))}</span>${permSelect("microphone", perms.microphone)}</div>
              <div class="perm-row"><span class="list-title">${esc(t("perm_geo"))}</span>${permSelect("geolocation", perms.geolocation)}</div>
            </div>
          </div>
        `
            : ""
        }

        <div class="card">
          <div class="card-title">${esc(t("summary_title"))}</div>
          <div class="form-grid">
            <div class="list-item"><div class="list-main"><div class="list-title mono" style="color:var(--accent)">${ab.stats.total_blocked.toLocaleString(loc)}</div><div class="list-sub">${esc(t("blocks_lbl"))}</div></div></div>
            <div class="list-item"><div class="list-main"><div class="list-title mono">${formatBytes(ab.stats.bytes_saved_est)}</div><div class="list-sub">${esc(t("saved_lbl"))}</div></div></div>
          </div>
          <button id="ab-update" class="btn btn-primary btn-block">${icon("refreshCw", 14)}<span>${esc(t("update_lists"))}</span></button>
        </div>

        <div class="card">
          <div class="card-title">${esc(t("manual_block_title"))}</div>
          <form id="ab-custom-form" style="display:flex;gap:8px">
            <input id="ab-custom-input" class="input mono" placeholder="ads.example.com" />
            <button type="submit" class="btn btn-sm">${esc(t("add_btn"))}</button>
          </form>
          ${
            ab.custom_domains.length
              ? `<div class="list-stack">${ab.custom_domains
                  .map(
                    (d) => `
                  <div class="list-item">
                    <span class="list-title mono">${esc(d)}</span>
                    <button class="icon-btn icon-btn-sm" data-rm-custom="${esc(d)}" title="${esc(t("remove"))}">${icon("x", 14)}</button>
                  </div>
                `
                  )
                  .join("")}</div>`
              : ""
          }
        </div>
      </div>
    `;

    document.getElementById("sb-close").addEventListener("click", () => toggleSidebar(null));
    document.getElementById("ab-global").addEventListener("change", (e) => send({ cmd: "set_adblock_global", enabled: e.target.checked }));
    const siteToggle = document.getElementById("ab-site");
    if (siteToggle) {
      siteToggle.addEventListener("change", (e) => send({ cmd: "set_adblock_site_allow", domain: dom, allowed: !e.target.checked }));
    }
    const darkToggle = document.getElementById("ab-site-dark");
    if (darkToggle) {
      darkToggle.addEventListener("change", () => send({ cmd: "toggle_site_dark_mode", domain: dom }));
    }
    aside.querySelectorAll("[data-perm-kind]").forEach((sel) => {
      sel.addEventListener("change", () =>
        send({ cmd: "set_site_permission", domain: dom, kind: sel.dataset.permKind, state: sel.value })
      );
    });
    document.getElementById("ab-update").addEventListener("click", () => send({ cmd: "update_adblock_lists" }));
    document.getElementById("ab-custom-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const val = document.getElementById("ab-custom-input").value.trim();
      if (val) send({ cmd: "add_custom_adblock_domain", domain: val });
    });
    aside.querySelectorAll("[data-rm-custom]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "remove_custom_adblock_domain", domain: btn.dataset.rmCustom }));
    });
  }

  function renderDownloadCardsHtml() {
    if (!state.downloads.length) {
      return `<div class="card"><span class="card-sub">${esc(t("dl_empty"))}</span></div>`;
    }
    return state.downloads
      .map((d) => {
        if (d.status === "blocked_risk") {
          return `
            <div class="card" style="gap:8px;border-color:var(--negative)">
              <div class="card-row">
                <div class="list-title" style="max-width:190px" title="${esc(d.filename)}">${esc(d.filename)}</div>
                <span class="meta-tag negative">${esc(t("risk_detected"))}</span>
              </div>
              <div class="card-sub" style="color:var(--negative);line-height:1.45">${esc(d.risk_reason || t("risk_default"))}</div>
              <div class="card-sub mono" style="font-size:11px;word-break:break-all">${esc(d.created_at)} · ${esc(d.url)}</div>
              <div class="card-row" style="padding-top:4px">
                <button type="button" class="btn btn-sm" data-dl-remove="${esc(d.id)}">${esc(t("discard"))}</button>
                <button type="button" class="proceed-link" data-dl-bypass="${esc(d.id)}">${esc(t("download_anyway"))}</button>
              </div>
            </div>
          `;
        }

        const pct =
          d.total_bytes > 0
            ? Math.min(100, Math.round((d.downloaded_bytes / d.total_bytes) * 100))
            : d.status === "completed"
            ? 100
            : 0;
        const scale = Math.max(0, Math.min(1, pct / 100));
        const speed = d.status === "downloading" && d.speed_bps > 0 ? `${formatBytes(d.speed_bps)}/s` : "";
        const statusTag =
          d.status === "completed"
            ? `<span class="meta-tag positive">${esc(t("status_completed"))}</span>`
            : d.status === "downloading"
            ? `<span class="meta-tag accent">${d.threads}x${speed ? " · " + speed : ""}</span>`
            : d.status === "paused"
            ? `<span class="meta-tag">${esc(t("status_paused"))}</span>`
            : d.status === "canceled"
            ? `<span class="meta-tag">${esc(t("status_canceled"))}</span>`
            : `<span class="meta-tag negative">${esc(d.status)}</span>`;

        const actions =
          d.status === "downloading"
            ? `<button class="btn btn-sm" data-dl-pause="${esc(d.id)}">${icon("pause", 13)}<span>${esc(t("pause"))}</span></button><button class="icon-btn icon-btn-sm" data-dl-cancel="${esc(d.id)}" title="${esc(t("cancel"))}">${icon("x", 14)}</button>`
            : d.status === "paused" || d.status === "error"
            ? `<button class="btn btn-sm btn-primary" data-dl-resume="${esc(d.id)}">${icon("play", 13)}<span>${esc(t("resume"))}</span></button><button class="icon-btn icon-btn-sm" data-dl-remove="${esc(d.id)}" title="${esc(t("remove_from_history"))}">${icon("x", 14)}</button>`
            : d.status === "completed"
            ? `<button class="btn btn-sm btn-primary" data-dl-open="${esc(d.id)}">${icon("external", 13)}<span>${esc(t("open"))}</span></button><button class="btn btn-sm" data-dl-folder="${esc(d.id)}">${icon("folder", 13)}<span>${esc(t("folder"))}</span></button><button class="icon-btn icon-btn-sm" data-dl-remove="${esc(d.id)}" title="${esc(t("remove_from_history"))}">${icon("x", 14)}</button>`
            : `<button class="icon-btn icon-btn-sm" data-dl-remove="${esc(d.id)}" title="${esc(t("remove_from_history"))}">${icon("x", 14)}</button>`;

        return `
          <div class="card" style="gap:8px">
            <div class="card-row">
              <div class="list-title" style="max-width:200px" title="${esc(d.filename)}">${esc(d.filename)}</div>
              ${statusTag}
            </div>
            <div class="progress-track"><div class="progress-fill ${d.status === "completed" ? "positive" : ""}" style="transform:scaleX(${scale.toFixed(3)})"></div></div>
            <div class="card-row">
              <span class="card-sub mono">${formatBytes(d.downloaded_bytes)}${d.total_bytes > 0 ? " / " + formatBytes(d.total_bytes) : ""} · ${pct}% · ${esc(d.created_at)}</span>
              <div style="display:flex;gap:4px;align-items:center">${actions}</div>
            </div>
            ${d.error ? `<div class="card-sub" style="color:var(--negative)">${esc(d.error)}</div>` : ""}
          </div>
        `;
      })
      .join("");
  }

  function bindDownloadActions(root) {
    root.querySelectorAll("[data-dl-pause]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_pause", id: b.dataset.dlPause })));
    root.querySelectorAll("[data-dl-resume]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_resume", id: b.dataset.dlResume })));
    root.querySelectorAll("[data-dl-cancel]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_cancel", id: b.dataset.dlCancel })));
    root.querySelectorAll("[data-dl-bypass]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_bypass_risk", id: b.dataset.dlBypass })));
    root.querySelectorAll("[data-dl-remove]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_remove_item", id: b.dataset.dlRemove })));
    root.querySelectorAll("[data-dl-open]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_open_file", id: b.dataset.dlOpen })));
    root.querySelectorAll("[data-dl-folder]").forEach((b) => b.addEventListener("click", () => send({ cmd: "download_open_folder", id: b.dataset.dlFolder })));
  }

  function renderDownloadsSidebar(aside) {
    aside.innerHTML = `
      <div class="sidebar-header">
        <div class="sidebar-title">${icon("download", 16)}<span>${esc(t("downloads"))}</span></div>
        <div style="display:flex;gap:4px;align-items:center">
          <button class="btn btn-sm" id="sb-dl-full">${esc(t("expand"))}</button>
          <button class="icon-btn icon-btn-sm" id="sb-close" aria-label="${esc(t("close"))}">${icon("x", 16)}</button>
        </div>
      </div>
      <div class="sidebar-body">
        <form id="sb-dl-form" class="card">
          <div class="card-row">
            <span class="card-title">${esc(t("segmented_dl"))}</span>
            <span class="meta-tag">${state.settings.download_threads}x</span>
          </div>
          <input id="sb-dl-url" class="input" placeholder="${esc(t("dl_url_ph"))}" />
          <div style="display:flex;gap:8px">
            <button type="submit" class="btn btn-primary btn-block">${esc(t("download_btn"))}</button>
            <button type="button" class="btn" id="sb-dl-clear">${esc(t("clear_short"))}</button>
          </div>
        </form>
        ${renderDownloadCardsHtml()}
      </div>
    `;

    document.getElementById("sb-close").addEventListener("click", () => toggleSidebar(null));
    document.getElementById("sb-dl-full").addEventListener("click", () => {
      send({ cmd: "new_tab", url: "aegis://downloads", incognito: false });
      toggleSidebar(null);
    });
    document.getElementById("sb-dl-clear").addEventListener("click", () => send({ cmd: "download_clear_completed" }));
    document.getElementById("sb-dl-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const url = document.getElementById("sb-dl-url").value.trim();
      if (url) {
        send({ cmd: "download_start_url", url, threads: state.settings.download_threads });
        document.getElementById("sb-dl-url").value = "";
      }
    });
    bindDownloadActions(aside);
  }

  function renderHistorySidebar(aside) {
    const items = state.history.slice(0, 60);
    aside.innerHTML = `
      <div class="sidebar-header">
        <div class="sidebar-title">${icon("clock", 16)}<span>${esc(t("history"))}</span></div>
        <div style="display:flex;gap:4px;align-items:center">
          <button class="btn btn-sm" id="sb-hist-full">${esc(t("view_all"))}</button>
          <button class="icon-btn icon-btn-sm" id="sb-close" aria-label="${esc(t("close"))}">${icon("x", 16)}</button>
        </div>
      </div>
      <div class="sidebar-body">
        <div style="display:flex;gap:8px">
          <button class="btn btn-sm btn-block" id="sb-h-hour">${esc(t("clear_1h"))}</button>
          <button class="btn btn-sm btn-block" id="sb-h-clear-data">${esc(t("cache_and_cookies"))}</button>
          <button class="btn btn-sm btn-danger" id="sb-h-all">${esc(t("all_short"))}</button>
        </div>
        <div class="list-stack">
          ${
            items.length === 0
              ? `<div class="card"><span class="card-sub">${esc(t("history_empty"))}</span></div>`
              : items
                  .map(
                    (h) => `
              <div class="list-item">
                <div class="list-main" data-open="${esc(h.url)}">
                  <div class="list-title">${esc(h.title)}</div>
                  <div class="list-sub mono">${esc(h.visited_at)} — ${esc(h.url)}</div>
                </div>
                <button class="icon-btn icon-btn-sm" data-del="${esc(h.id)}" title="${esc(t("remove"))}">${icon("x", 14)}</button>
              </div>
            `
                  )
                  .join("")
          }
        </div>
      </div>
    `;

    document.getElementById("sb-close").addEventListener("click", () => toggleSidebar(null));
    document.getElementById("sb-hist-full").addEventListener("click", () => {
      send({ cmd: "new_tab", url: "aegis://history", incognito: false });
      toggleSidebar(null);
    });
    document.getElementById("sb-h-hour").addEventListener("click", () => send({ cmd: "history_clear", scope: "hour" }));
    document.getElementById("sb-h-clear-data").addEventListener("click", () => {
      toggleSidebar(null);
      setClearDataModalOpen(true);
    });
    document.getElementById("sb-h-all").addEventListener("click", () => send({ cmd: "history_clear", scope: "all" }));
    aside.querySelectorAll("[data-open]").forEach((row) => {
      row.addEventListener("click", () => {
        const cur = activeTab();
        if (cur) send({ cmd: "navigate", tab_id: cur.id, input: row.dataset.open });
      });
    });
    aside.querySelectorAll("[data-del]").forEach((btn) => {
      btn.addEventListener("click", () => send({ cmd: "history_delete", id: btn.dataset.del }));
    });
  }

  // ===== EVENTOS DO BACKEND RUST =====
  function handleBackendMessage(rawData) {
    const msg = typeof rawData === "string" ? JSON.parse(rawData) : rawData;
    if (!msg || !msg.event) return;

      switch (msg.event) {
        case "full_state":
          state.tabs = msg.tabs || [];
          state.activeTabId = msg.active_tab_id || "";
          state.splitTabId = msg.split_tab_id || null;
          state.workspaces = msg.workspaces || [{ id: "default", name: "Pessoal" }];
          state.activeWorkspaceId = msg.active_workspace_id || "default";
          state.adblock = msg.adblock;
          state.downloads = msg.downloads || [];
          state.history = msg.history || [];
          state.bookmarks = msg.bookmarks || [];
          state.topSites = msg.top_sites || [];
          state.settings = msg.settings;
          state.notes = msg.notes || "";
          state.darkSites = msg.dark_sites || [];
          state.sitePermissions = msg.site_permissions || {};
          state.passwords = msg.passwords || [];
          if (msg.update_status) state.updateStatus = msg.update_status;
          if (msg.app_version) state.appVersion = msg.app_version;
          state.fullscreen = Boolean(msg.fullscreen);
          state.onboardingDone = Boolean(msg.onboarding_done);
          state.detectedBrowsers = msg.detected_browsers || [];
          applyThemeAndLayoutClasses();
          renderTabs();
          renderBookmarksBar();
          renderDownloadIndicator();
          renderSidebar();
          break;
        case "tabs_updated":
          state.tabs = msg.tabs || [];
          state.activeTabId = msg.active_tab_id || "";
          state.splitTabId = msg.split_tab_id || null;
          if (msg.workspaces) state.workspaces = msg.workspaces;
          if (msg.active_workspace_id) state.activeWorkspaceId = msg.active_workspace_id;
          if (msg.adblock) state.adblock = msg.adblock;
          renderTabs();
          if (state.sidebar === "shields") renderSidebar();
          break;
        case "adblock_updated":
          state.adblock = msg.adblock;
          renderNavBar();
          if (state.sidebar === "shields") renderSidebar();
          if (activeTab()?.url === "aegis://newtab") renderInternalPage(false);
          break;
        case "downloads_updated":
          state.downloads = msg.downloads || [];
          renderDownloadIndicator();
          if (state.sidebar === "downloads") renderSidebar();
          if (activeTab()?.url === "aegis://downloads") renderInternalPage(true);
          break;
        case "history_updated":
          state.history = msg.history || [];
          state.topSites = msg.top_sites || [];
          if (state.sidebar === "history") renderSidebar();
          if (activeTab()?.url === "aegis://history" || activeTab()?.url === "aegis://newtab") renderInternalPage(true);
          break;
        case "bookmarks_updated":
          state.bookmarks = msg.bookmarks || [];
          renderBookmarksBar();
          renderNavBar();
          break;
        case "settings_updated":
          state.settings = msg.settings;
          applyThemeAndLayoutClasses();
          renderTabs();
          renderBookmarksBar();
          renderSidebar();
          if (activeTab()?.is_internal) renderInternalPage(true);
          break;
        case "fullscreen_changed":
          state.fullscreen = Boolean(msg.fullscreen);
          applyThemeAndLayoutClasses();
          break;
        case "onboarding_updated":
          state.onboardingDone = Boolean(msg.onboarding_done);
          renderInternalPage(true);
          break;
        case "detected_browsers_updated":
          state.detectedBrowsers = msg.browsers || [];
          if (activeTab()?.is_internal) renderInternalPage(true);
          break;
        case "import_completed":
          state.lastImportSummary = msg.summary;
          if (activeTab()?.is_internal) renderInternalPage(true);
          break;
        case "dark_sites_updated":
          state.darkSites = msg.dark_sites || [];
          renderNavBar();
          if (state.sidebar === "shields") renderSidebar();
          break;
        case "permissions_updated":
          state.sitePermissions = msg.site_permissions || {};
          if (state.sidebar === "shields") renderSidebar();
          if (activeTab()?.url === "aegis://settings") renderInternalPage(true);
          break;
        case "passwords_updated":
          state.passwords = msg.passwords || [];
          if (state.sidebar === "passwords") renderSidebar();
          break;
        case "update_status_changed":
          state.updateStatus = msg.status;
          if (activeTab()?.url === "aegis://settings") renderInternalPage(true);
          break;
        case "password_prompt":
          showSavePasswordPrompt(msg);
          break;
        case "script_dialog_requested":
          showScriptDialog(msg);
          break;
        case "toast":
          showToast(msg.kind, msg.message);
          break;
      }
  }
  window.__aegisReceive = handleBackendMessage;
  if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener("message", (ev) => handleBackendMessage(ev.data));
  }

  // ===== BOTÕES E INTERAÇÕES =====
  document.getElementById("ws-select-top").addEventListener("change", (e) => {
    send({ cmd: "switch_workspace", id: e.target.value });
  });

  document.getElementById("btn-new-tab").addEventListener("click", () => send({ cmd: "new_tab", url: null, incognito: false }));
  document.getElementById("btn-new-incognito").addEventListener("click", () => send({ cmd: "new_tab", url: null, incognito: true }));
  document.getElementById("btn-new-window").addEventListener("click", () => send({ cmd: "new_window", url: null }));
  document.getElementById("vbtn-new-tab").addEventListener("click", () => send({ cmd: "new_tab", url: null, incognito: false }));
  document.getElementById("vbtn-new-incognito").addEventListener("click", () => send({ cmd: "new_tab", url: null, incognito: true }));

  document.getElementById("btn-vertical-tabs").addEventListener("click", () => send({ cmd: "set_vertical_tabs", enabled: !state.settings.vertical_tabs }));
  document.getElementById("btn-site-dark").addEventListener("click", () => {
    const dom = state.adblock.current_domain;
    if (dom) send({ cmd: "toggle_site_dark_mode", domain: dom });
  });
  document.getElementById("btn-translate").addEventListener("click", () => {
    const cur = activeTab();
    if (cur && !cur.is_internal) setTranslateBarOpen(!state.translateBarOpen);
  });
  document.getElementById("btn-translate-go").addEventListener("click", () => {
    const cur = activeTab();
    const lang = document.getElementById("translate-lang").value || "pt";
    if (cur && !cur.is_internal) send({ cmd: "translate_page", tab_id: cur.id, target_lang: lang });
  });
  document.getElementById("btn-translate-orig").addEventListener("click", () => {
    const cur = activeTab();
    if (cur && !cur.is_internal) send({ cmd: "restore_page_translation", tab_id: cur.id });
  });
  document.getElementById("btn-translate-close").addEventListener("click", () => setTranslateBarOpen(false));

  document.getElementById("btn-save-pass-yes").addEventListener("click", () => {
    const p = state.pendingPasswordPrompt;
    const editedUser = (document.getElementById("save-pass-user")?.value || "").trim();
    const editedPass = document.getElementById("save-pass-secret")?.value || "";
    if (p && editedUser && editedPass) {
      send({
        cmd: "password_save",
        domain: p.domain,
        url: p.url,
        username: editedUser,
        password: editedPass,
      });
    }
    showSavePasswordPrompt(null);
  });
  document.getElementById("btn-save-pass-no").addEventListener("click", () => showSavePasswordPrompt(null));
  document.getElementById("btn-save-pass-x").addEventListener("click", () => showSavePasswordPrompt(null));
  document.getElementById("btn-save-pass-eye").addEventListener("click", () => {
    const inp = document.getElementById("save-pass-secret");
    if (inp) inp.type = inp.type === "password" ? "text" : "password";
  });

  document.getElementById("clear-data-backdrop").addEventListener("click", (e) => {
    if (e.target.id === "clear-data-backdrop") setClearDataModalOpen(false);
  });
  document.getElementById("sd-ok").addEventListener("click", () => respondScriptDialog(true));
  document.getElementById("sd-cancel").addEventListener("click", () => respondScriptDialog(false));
  document.getElementById("sd-close").addEventListener("click", () => respondScriptDialog(false));
  document.getElementById("sd-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter") { e.preventDefault(); respondScriptDialog(true); }
    else if (e.key === "Escape") { e.preventDefault(); respondScriptDialog(false); }
  });
  document.getElementById("btn-clear-close").addEventListener("click", () => setClearDataModalOpen(false));
  document.getElementById("btn-clear-cancel").addEventListener("click", () => setClearDataModalOpen(false));
  document.getElementById("btn-clear-confirm").addEventListener("click", () => {
    const range = document.getElementById("clear-range").value || "all";
    const clear_history = document.getElementById("clear-opt-history").checked;
    const clear_cache = document.getElementById("clear-opt-cache").checked;
    const clear_cookies = document.getElementById("clear-opt-cookies").checked;
    setClearDataModalOpen(false);
    send({ cmd: "clear_browsing_data", range, clear_history, clear_cache, clear_cookies });
  });
  document.getElementById("btn-split").addEventListener("click", () => send({ cmd: "toggle_split_view", tab_id: null }));
  document.getElementById("btn-split-swap").addEventListener("click", () => send({ cmd: "swap_split_view" }));
  document.getElementById("btn-split-close").addEventListener("click", () => send({ cmd: "close_split_view" }));

  document.getElementById("btn-pip").addEventListener("click", () => {
    const cur = activeTab();
    if (cur && !cur.is_internal) send({ cmd: "toggle_picture_in_picture", tab_id: cur.id });
  });
  document.getElementById("btn-screenshot").addEventListener("click", () => {
    const cur = activeTab();
    if (cur && !cur.is_internal) send({ cmd: "capture_screenshot", tab_id: cur.id });
  });
  document.getElementById("btn-passwords").addEventListener("click", () => toggleSidebar("passwords"));
  document.getElementById("btn-notes").addEventListener("click", () => toggleSidebar("notes"));

  document.getElementById("btn-back").addEventListener("click", () => { const c = activeTab(); if (c) send({ cmd: "go_back", tab_id: c.id }); });
  document.getElementById("btn-forward").addEventListener("click", () => { const c = activeTab(); if (c) send({ cmd: "go_forward", tab_id: c.id }); });
  document.getElementById("btn-reload").addEventListener("click", () => {
    const c = activeTab();
    if (!c) return;
    if (c.is_loading) send({ cmd: "stop", tab_id: c.id });
    else send({ cmd: "reload", tab_id: c.id });
  });
  document.getElementById("btn-home").addEventListener("click", () => { const c = activeTab(); if (c) send({ cmd: "navigate", tab_id: c.id, input: "aegis://newtab" }); });

  const omniInput = document.getElementById("omnibox-input");
  document.getElementById("omnibox-form").addEventListener("submit", (e) => {
    e.preventDefault();
    closeOmniboxSuggestions();
    const cur = activeTab();
    const val = omniInput.value.trim();
    if (cur) {
      // Enter sempre pesquisa/navega exatamente o que o usuário digitou (nunca auto-abre sugestão)
      send({ cmd: "navigate", tab_id: cur.id, input: val || "aegis://newtab" });
      omniInput.blur();
    }
  });
  omniInput.addEventListener("focus", (e) => setTimeout(() => e.target.select(), 0));
  omniInput.addEventListener("input", (e) => renderOmniboxSuggestions(e.target.value));
  omniInput.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closeOmniboxSuggestions();
    }
  });
  omniInput.addEventListener("blur", () => {
    setTimeout(() => closeOmniboxSuggestions(), 120);
  });

  document.getElementById("btn-zoom-reset").addEventListener("click", () => { const c = activeTab(); if (c) send({ cmd: "zoom_set", tab_id: c.id, factor: 1.0 }); });
  document.getElementById("btn-bookmark").addEventListener("click", () => { const c = activeTab(); if (c && !c.is_internal) send({ cmd: "bookmark_toggle", url: c.url, title: c.title }); });

  document.getElementById("btn-find-close").addEventListener("click", () => setFindBarOpen(false));
  document.getElementById("btn-find-next").addEventListener("click", () => { const c = activeTab(); const q = document.getElementById("find-input").value; if (c && q) send({ cmd: "find_in_page", tab_id: c.id, query: q, backwards: false }); });
  document.getElementById("btn-find-prev").addEventListener("click", () => { const c = activeTab(); const q = document.getElementById("find-input").value; if (c && q) send({ cmd: "find_in_page", tab_id: c.id, query: q, backwards: true }); });
  document.getElementById("find-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      const c = activeTab();
      const q = e.target.value;
      if (c && q) send({ cmd: "find_in_page", tab_id: c.id, query: q, backwards: e.shiftKey });
    } else if (e.key === "Escape") {
      setFindBarOpen(false);
    }
  });

  // Command Palette events
  const cmdInput = document.getElementById("cmd-input");
  document.getElementById("cmd-backdrop").addEventListener("click", (e) => {
    if (e.target.id === "cmd-backdrop") setCommandPaletteOpen(false);
  });
  cmdInput.addEventListener("input", (e) => updateCommandPalette(e.target.value));
  cmdInput.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (state.cmdItems.length) {
        state.cmdIndex = (state.cmdIndex + 1) % state.cmdItems.length;
        renderCommandPaletteList();
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (state.cmdItems.length) {
        state.cmdIndex = (state.cmdIndex - 1 + state.cmdItems.length) % state.cmdItems.length;
        renderCommandPaletteList();
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      const it = state.cmdItems[state.cmdIndex];
      setCommandPaletteOpen(false);
      if (it) it.run();
    } else if (e.key === "Escape") {
      setCommandPaletteOpen(false);
    }
  });

  document.getElementById("btn-shields").addEventListener("click", () => toggleSidebar("shields"));
  document.getElementById("btn-downloads").addEventListener("click", () => toggleSidebar("downloads"));
  document.getElementById("btn-history").addEventListener("click", () => toggleSidebar("history"));
  document.getElementById("btn-settings").addEventListener("click", () => toggleSidebar("settings"));

  // ===== ATALHOS DE TECLADO =====
  window.addEventListener("keydown", (e) => {
    const k = e.key.toLowerCase();
    if (e.ctrlKey && !e.shiftKey && k === "k") {
      e.preventDefault();
      setCommandPaletteOpen(!state.cmdOpen);
    } else if (e.ctrlKey && e.shiftKey && k === "s") {
      e.preventDefault();
      const c = activeTab();
      if (c && !c.is_internal) send({ cmd: "capture_screenshot", tab_id: c.id });
    } else if (e.ctrlKey && !e.shiftKey && k === "t") {
      e.preventDefault();
      send({ cmd: "new_tab", url: null, incognito: false });
    } else if (e.ctrlKey && !e.shiftKey && k === "n") {
      e.preventDefault();
      send({ cmd: "new_window", url: null });
    } else if (e.ctrlKey && e.shiftKey && k === "b") {
      e.preventDefault();
      send({ cmd: "toggle_bookmarks_bar" });
    } else if (e.ctrlKey && !e.shiftKey && k === "p") {
      e.preventDefault();
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "print_page", tab_id: cur.id });
    } else if (e.ctrlKey && !e.shiftKey && k >= "1" && k <= "9") {
      e.preventDefault();
      const wsTabs = state.tabs.filter((t) => t.workspace_id === state.activeWorkspaceId);
      if (wsTabs.length) {
        const idx = k === "9" ? wsTabs.length - 1 : Math.min(wsTabs.length - 1, parseInt(k, 10) - 1);
        if (wsTabs[idx]) send({ cmd: "switch_tab", id: wsTabs[idx].id });
      }
    } else if (e.ctrlKey && e.key === "Tab") {
      e.preventDefault();
      const wsTabs = state.tabs.filter((t) => t.workspace_id === state.activeWorkspaceId);
      if (wsTabs.length > 1) {
        const curIdx = wsTabs.findIndex((t) => t.id === state.activeTabId);
        const nextIdx = e.shiftKey
          ? (curIdx - 1 + wsTabs.length) % wsTabs.length
          : (curIdx + 1) % wsTabs.length;
        send({ cmd: "switch_tab", id: wsTabs[nextIdx].id });
      }
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "go_back", tab_id: cur.id });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "go_forward", tab_id: cur.id });
    } else if (e.ctrlKey && e.shiftKey && k === "n") {
      e.preventDefault();
      send({ cmd: "new_tab", url: null, incognito: true });
    } else if (e.ctrlKey && e.shiftKey && k === "t") {
      e.preventDefault();
      send({ cmd: "reopen_closed_tab" });
    } else if (e.ctrlKey && !e.shiftKey && k === "w") {
      e.preventDefault();
      const cur = activeTab();
      if (cur) send({ cmd: "close_tab", id: cur.id });
    } else if (e.ctrlKey && k === "l") {
      e.preventDefault();
      omniInput.focus();
      omniInput.select();
    } else if (e.ctrlKey && k === "f") {
      e.preventDefault();
      setFindBarOpen(true);
    } else if (e.ctrlKey && (e.key === "=" || e.key === "+")) {
      e.preventDefault();
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "zoom_set", tab_id: cur.id, factor: (cur.zoom || 1.0) + 0.1 });
    } else if (e.ctrlKey && e.key === "-") {
      e.preventDefault();
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "zoom_set", tab_id: cur.id, factor: (cur.zoom || 1.0) - 0.1 });
    } else if (e.ctrlKey && e.key === "0") {
      e.preventDefault();
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "zoom_set", tab_id: cur.id, factor: 1.0 });
    } else if (e.ctrlKey && k === "h") {
      e.preventDefault();
      toggleSidebar("history");
    } else if (e.ctrlKey && k === "j") {
      e.preventDefault();
      toggleSidebar("downloads");
    } else if (e.key === "F11") {
      e.preventDefault();
      send({ cmd: "toggle_fullscreen" });
    } else if (e.ctrlKey && e.shiftKey && e.key === "Delete") {
      e.preventDefault();
      setClearDataModalOpen(true);
    } else if (e.key === "Escape") {
      if (state.pendingScriptDialog) respondScriptDialog(false);
      else if (state.clearDataOpen) setClearDataModalOpen(false);
      else if (state.cmdOpen) setCommandPaletteOpen(false);
      else if (state.findOpen) setFindBarOpen(false);
      else if (state.translateBarOpen) setTranslateBarOpen(false);
      else if (state.pendingPasswordPrompt) showSavePasswordPrompt(null);
    } else if (e.key === "F5" || (e.ctrlKey && k === "r")) {
      e.preventDefault();
      const cur = activeTab();
      if (cur) send({ cmd: "reload", tab_id: cur.id });
    } else if (e.key === "F12") {
      const cur = activeTab();
      if (cur && !cur.is_internal) send({ cmd: "open_devtools", tab_id: cur.id });
    }
  });

  setInterval(() => {
    const ck = document.getElementById("nt-clock");
    if (ck) ck.textContent = new Date().toLocaleTimeString(fmtLocale(), { hour: "2-digit", minute: "2-digit" });
  }, 15000);

  send({ cmd: "init" });
  setTimeout(syncLayoutOffsets, 120);
})();
