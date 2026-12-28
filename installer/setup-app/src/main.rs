#![windows_subsystem = "windows"]

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::WindowBuilder;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Environment, ICoreWebView2EnvironmentOptions,
};
use webview2_com::{
    take_pwstr, CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, WebMessageReceivedEventHandler,
};
use windows::core::{w, Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellExecuteW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{
    LoadIconW, SendMessageW, ICON_BIG, ICON_SMALL, SW_SHOWNORMAL, WM_SETICON,
};

const APP_NAME: &str = "Aegis Browser";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const EMBEDDED_BROWSER_EXE: &[u8] = include_bytes!("../../../target/release/aegis-browser.exe");
const EMBEDDED_ICON_ICO: &[u8] = include_bytes!("../../../assets/aegis.ico");
const LOGO_DATA_URI: &str = include_str!("../../../ui/logo_data_uri.txt");
const SETUP_HTML_TEMPLATE: &str = include_str!("setup_ui.html");

struct StaCom<T>(T);
unsafe impl<T> Send for StaCom<T> {}
unsafe impl<T> Sync for StaCom<T> {}

enum SetupEvent {
    EnvReady(StaCom<ICoreWebView2Environment>),
    CtrlReady(StaCom<ICoreWebView2Controller>),
    UiMsg(String),
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum SetupCmd {
    Install {
        desktop: bool,
        start_menu: bool,
        launch: bool,
    },
    Uninstall {
        wipe_data: bool,
    },
    OpenDefault,
    LaunchAndClose,
    Close,
}

fn install_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"))
        .join("Programs")
        .join("AegisBrowser")
}

fn desktop_shortcut_path() -> Option<PathBuf> {
    dirs::desktop_dir().map(|d| d.join(format!("{APP_NAME}.lnk")))
}

fn start_menu_shortcut_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| {
        d.join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(format!("{APP_NAME}.lnk"))
    })
}

fn main() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let is_uninstall = std::env::args().any(|a| a.eq_ignore_ascii_case("--uninstall"));
    let target_dir = install_dir();

    let event_loop = EventLoopBuilder::<SetupEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title(if is_uninstall {
            "Desinstalar Aegis Browser"
        } else {
            "Instalar Aegis Browser"
        })
        .with_inner_size(LogicalSize::new(520.0, 450.0))
        .with_resizable(false)
        .with_maximizable(false)
        .build(&event_loop)
        .expect("Falha ao criar janela do instalador");

    let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
    apply_dark_titlebar(hwnd);
    apply_window_icon(hwnd);

    // Inicia WebView2 usando uma pasta temporária leve que não trava a pasta de instalação
    let wv_data = std::env::temp_dir().join("AegisSetupWebView2");
    let _ = std::fs::create_dir_all(&wv_data);
    let data_h = HSTRING::from(wv_data.to_string_lossy().as_ref());
    let opts: ICoreWebView2EnvironmentOptions = CoreWebView2EnvironmentOptions::default().into();

    {
        let p = proxy.clone();
        unsafe {
            let h = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                move |res, env| {
                    if res.is_ok() {
                        if let Some(e) = env {
                            let _ = p.send_event(SetupEvent::EnvReady(StaCom(e)));
                        }
                    }
                    Ok(())
                },
            ));
            let _ = CreateCoreWebView2EnvironmentWithOptions(
                PCWSTR::null(),
                PCWSTR(data_h.as_ptr()),
                &opts,
                &h,
            );
        }
    }

    let mut controller: Option<ICoreWebView2Controller> = None;
    let mut webview: Option<ICoreWebView2> = None;
    let mut schedule_self_delete = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if schedule_self_delete {
                    schedule_uninstall_cleanup(&target_dir);
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                if let Some(ref c) = controller {
                    unsafe {
                        let _ = c.SetBounds(RECT {
                            left: 0,
                            top: 0,
                            right: new_size.width as i32,
                            bottom: new_size.height as i32,
                        });
                    }
                }
            }
            Event::UserEvent(ev) => match ev {
                SetupEvent::EnvReady(env) => {
                    let p = proxy.clone();
                    unsafe {
                        let h = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                            move |res, ctrl| {
                                if res.is_ok() {
                                    if let Some(c) = ctrl {
                                        let _ = p.send_event(SetupEvent::CtrlReady(StaCom(c)));
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let _ = env.0.CreateCoreWebView2Controller(hwnd, &h);
                    }
                }
                SetupEvent::CtrlReady(ctrl) => {
                    let c = ctrl.0;
                    let sz = window.inner_size();
                    unsafe {
                        let _ = c.SetBounds(RECT {
                            left: 0,
                            top: 0,
                            right: sz.width as i32,
                            bottom: sz.height as i32,
                        });
                        let _ = c.SetIsVisible(true);
                        if let Ok(wv) = c.CoreWebView2() {
                            if let Ok(s) = wv.Settings() {
                                let _ = s.SetAreDefaultContextMenusEnabled(false);
                                let _ = s.SetAreDevToolsEnabled(false);
                                let _ = s.SetIsStatusBarEnabled(false);
                                let _ = s.SetIsZoomControlEnabled(false);
                                let _ = s.SetIsWebMessageEnabled(true);
                                let _ = s.SetAreHostObjectsAllowed(false);
                            }
                            let p = proxy.clone();
                            let mut token = Default::default();
                            let h = WebMessageReceivedEventHandler::create(Box::new(
                                move |_, args| {
                                    if let Some(a) = args {
                                        let mut raw = windows::core::PWSTR::null();
                                        if a.TryGetWebMessageAsString(&mut raw).is_ok() {
                                            let txt = take_pwstr(raw);
                                            let _ = p.send_event(SetupEvent::UiMsg(txt));
                                        }
                                    }
                                    Ok(())
                                },
                            ));
                            let _ = wv.add_WebMessageReceived(&h, &mut token);

                            let html = SETUP_HTML_TEMPLATE
                                .replace("__AEGIS_LOGO_URI__", LOGO_DATA_URI.trim())
                                .replace("__AEGIS_VERSION__", APP_VERSION)
                                .replace(
                                    "__INSTALL_DIR__",
                                    &target_dir.to_string_lossy(),
                                )
                                .replace(
                                    "__IS_UNINSTALL__",
                                    if is_uninstall { "true" } else { "false" },
                                );
                            let html_h = HSTRING::from(html.as_str());
                            let _ = wv.NavigateToString(PCWSTR(html_h.as_ptr()));
                            webview = Some(wv);
                        }
                    }
                    controller = Some(c);
                }
                SetupEvent::UiMsg(raw) => {
                    let Ok(cmd) = serde_json::from_str::<SetupCmd>(&raw) else {
                        return;
                    };
                    match cmd {
                        SetupCmd::Close => {
                            if schedule_self_delete {
                                schedule_uninstall_cleanup(&target_dir);
                            }
                            *control_flow = ControlFlow::Exit;
                        }
                        SetupCmd::OpenDefault => {
                            open_uri("ms-settings:defaultapps?registeredAppUser=AegisBrowser");
                        }
                        SetupCmd::LaunchAndClose => {
                            let exe = target_dir.join("aegis-browser.exe");
                            if exe.exists() {
                                let _ = Command::new(&exe).spawn();
                            }
                            *control_flow = ControlFlow::Exit;
                        }
                        SetupCmd::Install {
                            desktop,
                            start_menu,
                            launch,
                        } => {
                            if let Some(ref wv) = webview {
                                emit_ui(wv, r#"{"event":"progress","pct":25,"text":"Copiando Aegis Browser..."}"#);
                                match perform_install(&target_dir, desktop, start_menu) {
                                    Ok(exe_path) => {
                                        emit_ui(wv, r#"{"event":"progress","pct":100,"text":"Concluído!"}"#);
                                        emit_ui(wv, r#"{"event":"done"}"#);
                                        if launch {
                                            let _ = Command::new(&exe_path).spawn();
                                        }
                                    }
                                    Err(err) => {
                                        let payload = serde_json::json!({ "event": "error", "text": err });
                                        emit_ui(wv, &payload.to_string());
                                    }
                                }
                            }
                        }
                        SetupCmd::Uninstall { wipe_data } => {
                            if let Some(ref wv) = webview {
                                emit_ui(wv, r#"{"event":"progress","pct":40,"text":"Removendo arquivos e atalhos..."}"#);
                                match perform_uninstall(&target_dir, wipe_data) {
                                    Ok(()) => {
                                        schedule_self_delete = true;
                                        emit_ui(wv, r#"{"event":"progress","pct":100,"text":"Removido!"}"#);
                                        emit_ui(wv, r#"{"event":"done"}"#);
                                    }
                                    Err(err) => {
                                        let payload = serde_json::json!({ "event": "error", "text": err });
                                        emit_ui(wv, &payload.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            },
            _ => {}
        }
    });
}

fn emit_ui(wv: &ICoreWebView2, json: &str) {
    let h = HSTRING::from(json);
    unsafe {
        let _ = wv.PostWebMessageAsJson(PCWSTR(h.as_ptr()));
    }
}

fn perform_install(
    target_dir: &Path,
    create_desktop: bool,
    create_start_menu: bool,
) -> Result<PathBuf, String> {
    // Fecha instâncias em execução do navegador para substituir o executável sem erro de acesso
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "aegis-browser.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    std::thread::sleep(std::time::Duration::from_millis(250));

    std::fs::create_dir_all(target_dir)
        .map_err(|e| format!("Não foi possível criar a pasta de instalação: {e}"))?;

    let exe_dest = target_dir.join("aegis-browser.exe");
    let ico_dest = target_dir.join("aegis.ico");
    let uninst_dest = target_dir.join("Uninstall.exe");

    std::fs::write(&exe_dest, EMBEDDED_BROWSER_EXE)
        .map_err(|e| format!("Erro ao gravar aegis-browser.exe (feche o navegador se estiver aberto): {e}"))?;
    let _ = std::fs::write(&ico_dest, EMBEDDED_ICON_ICO);

    if let Ok(cur_exe) = std::env::current_exe() {
        if cur_exe != uninst_dest {
            let _ = std::fs::copy(&cur_exe, &uninst_dest);
        }
    }

    if create_desktop {
        if let Some(lnk) = desktop_shortcut_path() {
            let _ = create_shortcut(&lnk, &exe_dest, target_dir, &ico_dest);
        }
    }
    if create_start_menu {
        if let Some(lnk) = start_menu_shortcut_path() {
            if let Some(p) = lnk.parent() {
                let _ = std::fs::create_dir_all(p);
            }
            let _ = create_shortcut(&lnk, &exe_dest, target_dir, &ico_dest);
        }
    }

    register_windows_entries(target_dir, &exe_dest, &uninst_dest)?;
    Ok(exe_dest)
}

fn perform_uninstall(target_dir: &Path, wipe_data: bool) -> Result<(), String> {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "aegis-browser.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    std::thread::sleep(std::time::Duration::from_millis(250));

    if let Some(lnk) = desktop_shortcut_path() {
        let _ = std::fs::remove_file(lnk);
    }
    if let Some(lnk) = start_menu_shortcut_path() {
        let _ = std::fs::remove_file(lnk);
    }

    unregister_windows_entries();

    let _ = std::fs::remove_file(target_dir.join("aegis-browser.exe"));
    let _ = std::fs::remove_file(target_dir.join("aegis.ico"));
    let _ = std::fs::remove_file(target_dir.join("Desinstalar-Aegis.ps1"));

    if wipe_data {
        if let Some(local) = dirs::data_local_dir() {
            let _ = std::fs::remove_dir_all(local.join("AegisBrowser"));
        }
        if let Some(roam) = dirs::config_dir() {
            let _ = std::fs::remove_dir_all(roam.join("AegisBrowser"));
        }
    }
    Ok(())
}

fn schedule_uninstall_cleanup(target_dir: &Path) {
    let uninst = target_dir.join("Uninstall.exe");
    let script = format!(
        "timeout /t 2 /nobreak >NUL & del /f /q \"{}\" & rmdir \"{}\"",
        uninst.display(),
        target_dir.display()
    );
    let _ = Command::new("cmd")
        .args(["/C", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn create_shortcut(
    lnk_path: &Path,
    target_exe: &Path,
    working_dir: &Path,
    icon_path: &Path,
) -> Result<(), ()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(|_| ())?;
        let target_h = HSTRING::from(target_exe.to_string_lossy().as_ref());
        let dir_h = HSTRING::from(working_dir.to_string_lossy().as_ref());
        let desc_h = HSTRING::from("Navegador leve e seguro em Rust com AdBlock embutido");
        let icon_h = HSTRING::from(icon_path.to_string_lossy().as_ref());

        link.SetPath(PCWSTR(target_h.as_ptr())).map_err(|_| ())?;
        link.SetWorkingDirectory(PCWSTR(dir_h.as_ptr())).map_err(|_| ())?;
        link.SetDescription(PCWSTR(desc_h.as_ptr())).map_err(|_| ())?;
        if icon_path.exists() {
            let _ = link.SetIconLocation(PCWSTR(icon_h.as_ptr()), 0);
        }

        let pf: IPersistFile = link.cast().map_err(|_| ())?;
        let lnk_h = HSTRING::from(lnk_path.to_string_lossy().as_ref());
        pf.Save(PCWSTR(lnk_h.as_ptr()), true).map_err(|_| ())?;
    }
    Ok(())
}

fn reg_set_sz(subkey: &str, name: Option<&str>, value: &str) {
    unsafe {
        let mut hkey = HKEY::default();
        let sub_h = HSTRING::from(subkey);
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub_h.as_ptr()),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
        .is_ok()
        {
            let name_h = name.map(HSTRING::from);
            let name_ptr = match &name_h {
                Some(h) => PCWSTR(h.as_ptr()),
                None => PCWSTR::null(),
            };
            let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            let _ = RegSetValueExW(hkey, name_ptr, 0, REG_SZ, Some(bytes));
            let _ = RegCloseKey(hkey);
        }
    }
}

fn reg_set_dword(subkey: &str, name: &str, value: u32) {
    unsafe {
        let mut hkey = HKEY::default();
        let sub_h = HSTRING::from(subkey);
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub_h.as_ptr()),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
        .is_ok()
        {
            let name_h = HSTRING::from(name);
            let bytes = value.to_le_bytes();
            let _ = RegSetValueExW(hkey, PCWSTR(name_h.as_ptr()), 0, REG_DWORD, Some(&bytes));
            let _ = RegCloseKey(hkey);
        }
    }
}

fn register_windows_entries(
    install_dir: &Path,
    exe_path: &Path,
    uninst_path: &Path,
) -> Result<(), String> {
    let exe_str = exe_path.to_string_lossy().to_string();
    let dir_str = install_dir.to_string_lossy().to_string();
    let uninst_cmd = format!("\"{}\" --uninstall", uninst_path.to_string_lossy());
    let prog_id = "AegisBrowserHTML";

    // ProgID + protocolos http/https/.html
    reg_set_sz(&format!(r"Software\Classes\{prog_id}"), None, "Aegis Browser Document");
    reg_set_sz(&format!(r"Software\Classes\{prog_id}\DefaultIcon"), None, &format!("\"{exe_str}\",0"));
    reg_set_sz(
        &format!(r"Software\Classes\{prog_id}\shell\open\command"),
        None,
        &format!("\"{exe_str}\" \"%1\""),
    );

    let cap = r"Software\Clients\StartMenuInternet\AegisBrowser\Capabilities";
    reg_set_sz(cap, Some("ApplicationName"), APP_NAME);
    reg_set_sz(
        cap,
        Some("ApplicationDescription"),
        "Ultra-lightweight native Windows browser built in Rust with built-in AdBlock.",
    );
    reg_set_sz(&format!(r"{cap}\URLAssociations"), Some("http"), prog_id);
    reg_set_sz(&format!(r"{cap}\URLAssociations"), Some("https"), prog_id);
    reg_set_sz(&format!(r"{cap}\FileAssociations"), Some(".htm"), prog_id);
    reg_set_sz(&format!(r"{cap}\FileAssociations"), Some(".html"), prog_id);
    reg_set_sz(r"Software\RegisteredApplications", Some("AegisBrowser"), cap);

    // Registro oficial em Aplicativos Instalados do Windows
    let uninst_key = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AegisBrowser";
    let est_kb = ((EMBEDDED_BROWSER_EXE.len() + 300_000) / 1024) as u32;
    reg_set_sz(uninst_key, Some("DisplayName"), APP_NAME);
    reg_set_sz(uninst_key, Some("DisplayVersion"), APP_VERSION);
    reg_set_sz(uninst_key, Some("Publisher"), "Aegis Browser");
    reg_set_sz(uninst_key, Some("DisplayIcon"), &exe_str);
    reg_set_sz(uninst_key, Some("InstallLocation"), &dir_str);
    reg_set_sz(uninst_key, Some("UninstallString"), &uninst_cmd);
    reg_set_dword(uninst_key, "NoModify", 1);
    reg_set_dword(uninst_key, "NoRepair", 1);
    reg_set_dword(uninst_key, "EstimatedSize", est_kb);

    Ok(())
}

fn unregister_windows_entries() {
    unsafe {
        for key in [
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AegisBrowser",
            r"Software\Clients\StartMenuInternet\AegisBrowser",
            r"Software\Classes\AegisBrowserHTML",
        ] {
            let h = HSTRING::from(key);
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(h.as_ptr()));
        }
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!(r"Software\RegisteredApplications"),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_ok()
        {
            let _ = RegDeleteValueW(hkey, w!("AegisBrowser"));
            let _ = RegCloseKey(hkey);
        }
    }
}

fn open_uri(uri: &str) {
    let h = HSTRING::from(uri);
    unsafe {
        let _ = ShellExecuteW(
            HWND::default(),
            w!("open"),
            PCWSTR(h.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

fn apply_dark_titlebar(hwnd: HWND) {
    unsafe {
        let dark = BOOL(1);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            std::mem::size_of::<BOOL>() as u32,
        );
        let caption_color: u32 = 0x00100F0F;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_color as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        let text_color: u32 = 0x00EDEDED;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            &text_color as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn apply_window_icon(hwnd: HWND) {
    unsafe {
        let Ok(hmod) = GetModuleHandleW(None) else {
            return;
        };
        let Ok(hicon) = LoadIconW(hmod, PCWSTR(1usize as *const u16)) else {
            return;
        };
        let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(hicon.0 as isize));
        let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(hicon.0 as isize));
    }
}
