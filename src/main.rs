#![windows_subsystem = "windows"]

mod adblock;
mod browser;
mod downloader;
mod importer;
mod protocol;
mod security;
mod storage;
mod updater;

use std::sync::Arc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::WindowBuilder;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    LoadIconW, SendMessageW, ICON_BIG, ICON_SMALL, WM_SETICON,
};

use crate::adblock::AdBlockEngine;
use crate::browser::{apply_titlebar_theme, AppEvent, BrowserApp};
use crate::downloader::DownloadManager;
use crate::protocol::BackendEvent;
use crate::storage::Storage;

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("Falha ao criar runtime Tokio");

    let storage = Arc::new(Storage::load());
    let snap = storage.snapshot();

    // Suporta abrir URL passada pelo Windows e múltiplas janelas (--new-window), bloqueando esquemas perigosos
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let is_secondary_window = raw_args.iter().any(|a| a == "--new-window");
    let cli_url = raw_args
        .into_iter()
        .find(|a| {
            a != "--new-window"
                && !security::is_dangerous_scheme(a)
                && (a.starts_with("http://") || a.starts_with("https://") || a.contains('.'))
        });

    let adblock = Arc::new(AdBlockEngine::new(
        storage.data_dir.clone(),
        snap.adblock_total,
        snap.adblock_bytes_saved,
        snap.adblock_time_saved_ms,
        snap.adblock_allowed_sites.clone(),
        snap.adblock_custom_domains.clone(),
        snap.settings.cosmetic_filtering,
    ));

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let event_proxy = event_loop.create_proxy();

    let dl_proxy = event_proxy.clone();
    let downloader = DownloadManager::with_initial_history(
        rt.handle().clone(),
        snap.downloads_history.clone(),
        Arc::new(move |list| {
            let _ = dl_proxy.send_event(AppEvent::DownloadsChanged(list));
        }),
    );

    let window = WindowBuilder::new()
        .with_title("Aegis Browser")
        .with_inner_size(LogicalSize::new(1340.0, 840.0))
        .with_min_inner_size(LogicalSize::new(760.0, 520.0))
        .build(&event_loop)
        .expect("Falha ao criar janela principal");

    let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
    apply_titlebar_theme(hwnd, snap.settings.theme == "light");
    apply_window_icon(hwnd);

    let size = window.inner_size();
    let scale = window.scale_factor();

    let mut app = BrowserApp::new(
        hwnd,
        scale,
        size.width as i32,
        size.height as i32,
        storage,
        adblock,
        downloader,
        event_proxy.clone(),
        rt.handle().clone(),
        cli_url,
        is_secondary_window,
    );

    app.init_webview2_environment();
    app.schedule_startup_update_check();

    // Economia de memória silenciosa em segundo plano (verifica a cada 15s)
    {
        let tick_proxy = event_proxy.clone();
        rt.spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(15));
            loop {
                interval.tick().await;
                if tick_proxy.send_event(AppEvent::TickAutoSuspend).is_err() {
                    break;
                }
            }
        });
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.save_session();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                app.on_resize(
                    new_size.width as i32,
                    new_size.height as i32,
                    window.scale_factor(),
                );
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { scale_factor, .. },
                ..
            } => {
                let s = window.inner_size();
                app.on_resize(s.width as i32, s.height as i32, scale_factor);
            }
            Event::UserEvent(app_ev) => match app_ev {
                AppEvent::EnvReady(env) => app.on_env_ready(env.0),
                AppEvent::UiControllerReady(ctrl) => app.on_ui_controller_ready(ctrl.0),
                AppEvent::TabControllerReady {
                    tab_id,
                    controller,
                    initial_url,
                } => app.on_tab_controller_ready(tab_id, controller.0, initial_url),
                AppEvent::UiMessage(msg) => app.handle_ui_message(&msg, &window),
                AppEvent::TabContentMessage { tab_id, message } => {
                    app.on_tab_content_message(&tab_id, message)
                }
                AppEvent::TabNavStarting { tab_id, url } => app.on_tab_nav_starting(&tab_id, url),
                AppEvent::TabNavCompleted { tab_id } => app.on_tab_nav_completed(&tab_id),
                AppEvent::TabSourceChanged { tab_id, url } => {
                    app.on_tab_source_changed(&tab_id, url)
                }
                AppEvent::TabTitleChanged { tab_id, title } => {
                    app.on_tab_title_changed(&tab_id, title)
                }
                AppEvent::TabHistoryChanged {
                    tab_id,
                    can_back,
                    can_forward,
                } => app.on_tab_history_changed(&tab_id, can_back, can_forward),
                AppEvent::TabAudioChanged {
                    tab_id,
                    audible,
                    muted,
                } => app.on_tab_audio_changed(&tab_id, audible, muted),
                AppEvent::TabNewWindow {
                    url,
                    incognito,
                    args,
                    deferral,
                } => app.open_new_window_tab(
                    url,
                    incognito,
                    args.map(|x| x.0),
                    deferral.map(|x| x.0),
                ),
                AppEvent::TabWindowCloseRequested { tab_id } => app.close_tab(&tab_id),
                AppEvent::TabAdBlocked { tab_id } => app.on_tab_ad_blocked(&tab_id),
                AppEvent::TabDownloadIntercepted {
                    url,
                    suggested_name,
                    cookie_header,
                    referer,
                } => app.on_download_intercepted(url, suggested_name, cookie_header, referer),
                AppEvent::TabSuspended { tab_id, ok } => app.on_tab_suspended(&tab_id, ok),
                AppEvent::TabFullscreenChanged { fullscreen } => {
                    app.set_fullscreen(fullscreen, &window)
                }
                AppEvent::ScreenshotSaved { ok } => app.on_screenshot_saved(ok),
                AppEvent::DownloadsChanged(list) => {
                    app.storage.save_downloads_history(list.clone());
                    app.emit(&BackendEvent::DownloadsUpdated { downloads: list });
                }
                AppEvent::AdblockListsUpdated(res) => app.on_adblock_lists_updated(res),
                AppEvent::SponsorBlockReady {
                    tab_id,
                    video_id,
                    segments,
                } => app.on_sponsorblock_ready(&tab_id, &video_id, segments),
                AppEvent::TranslationReady {
                    tab_id,
                    target_lang,
                    result,
                } => app.on_translation_ready(&tab_id, &target_lang, result),
                AppEvent::BrowsingDataCleared(ok) => app.on_browsing_data_cleared(ok),
                AppEvent::TabBlockedNavigation {
                    tab_id,
                    url,
                    reason,
                } => app.show_blocked_page(&tab_id, &url, &reason),
                AppEvent::TabNavError {
                    tab_id,
                    url,
                    code,
                    reason,
                } => app.show_error_page(&tab_id, &url, &code, &reason),
                AppEvent::TabScriptDialogOpening {
                    kind,
                    domain,
                    message,
                    default_text,
                    args,
                    deferral,
                } => app.on_script_dialog_opening(kind, domain, message, default_text, args.0, deferral.0),
                AppEvent::UpdateChecked(status) => app.on_update_checked(status),
                AppEvent::UpdateStaged(res) => app.on_update_staged(res),
                AppEvent::TickAutoSuspend => app.on_tick_auto_suspend(),
            },
            _ => {}
        }
    });
}

fn apply_window_icon(hwnd: HWND) {
    unsafe {
        if let Ok(hinst) = GetModuleHandleW(None) {
            // Recurso #1 embutido via assets/aegis.rc
            if let Ok(hicon) = LoadIconW(hinst, PCWSTR(1 as *const u16)) {
                let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(hicon.0 as isize));
                let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(hicon.0 as isize));
            }
        }
    }
}
