#![windows_subsystem = "windows"]

pub use tailremote_core::{config, i18n, key_map, key_router, log, scripts};
mod key_capture;
mod launcher;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use serde_json::{json, Value};
use url::Url;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2,
    ICoreWebView2AcceleratorKeyPressedEventArgs, ICoreWebView2Controller,
    ICoreWebView2DownloadStartingEventArgs, ICoreWebView2Environment,
    ICoreWebView2NavigationCompletedEventArgs, ICoreWebView2NavigationStartingEventArgs,
    ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2ProcessFailedEventArgs,
    ICoreWebView2Settings3, ICoreWebView2WebMessageReceivedEventArgs, ICoreWebView2_4,
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    COREWEBVIEW2_PHYSICAL_KEY_STATUS,
    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, ContainsFullScreenElementChangedEventHandler,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    DownloadStartingEventHandler, ExecuteScriptCompletedHandler, NavigationCompletedEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler, ProcessFailedEventHandler,
    WebMessageReceivedEventHandler,
};
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    GlobalFree, HGLOBAL, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::HiDpi::{
    GetDpiForSystem, GetDpiForWindow, SetProcessDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_CONTROL, VK_F11, VK_V,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateMenu, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, GetClientRect, GetMessageW, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowRect, IsIconic, LoadCursorW, LoadImageW, MessageBoxW, PostMessageW, PostQuitMessage,
    RegisterClassW, SendMessageW, SetForegroundWindow, SetMenu, SetWindowLongPtrW, SetWindowPos,
    SetWindowTextW, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, GWL_EXSTYLE, GWL_STYLE,
    HICON, HMENU, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTLEFT, HTRIGHT, HTTOP,
    HTTOPLEFT, HTTOPRIGHT, ICON_BIG, ICON_SMALL, IDC_ARROW, IDNO, IDYES, IMAGE_ICON,
    LR_DEFAULTCOLOR, MB_ICONERROR, MB_ICONINFORMATION, MB_OK,
    MB_YESNOCANCEL, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    MINMAXINFO, MSG,
    SM_CXICON, SM_CXSCREEN, SM_CXSMICON, SM_CYICON, SM_CYSCREEN, SM_CYSMICON,
    SWP_FRAMECHANGED, SWP_NOOWNERZORDER, SWP_NOZORDER, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
    WM_ACTIVATE, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_DESTROY, WM_DPICHANGED,
    WM_GETMINMAXINFO, WM_KILLFOCUS, WM_NCLBUTTONDOWN, WM_SETFOCUS, WM_SETICON, WM_SIZE,
    WNDCLASSW, WS_MINIMIZEBOX, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_SYSMENU,
};

const CLASS_NAME: &str = "TailRemoteViewerMainWindow";
const WINDOW_TITLE: &str = "TailRemote Viewer";
const MAX_CLIPBOARD_BYTES: usize = 16 * 1024 * 1024;
const CF_UNICODETEXT: u32 = 13;

const LAUNCHER_W: i32 = 540;
const LAUNCHER_H: i32 = 420;
const LAUNCHER_MIN_W: i32 = 460;
const LAUNCHER_MIN_H: i32 = 360;
const VIEWER_W: i32 = 1440;
const VIEWER_H: i32 = 900;
const VIEWER_MIN_W: i32 = 640;
const VIEWER_MIN_H: i32 = 400;

fn scale_for_dpi(logical: i32, dpi: u32) -> i32 {
    let dpi = if dpi == 0 { 96 } else { dpi };
    ((logical as i64 * dpi as i64 + 48) / 96) as i32
}

fn scale_for_hwnd(hwnd: HWND, logical: i32) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    scale_for_dpi(logical, dpi)
}

fn scale_for_system(logical: i32) -> i32 {
    let dpi = unsafe { GetDpiForSystem() };
    scale_for_dpi(logical, dpi)
}

const IDM_CONNECT: usize = 1001;
const IDM_RELOAD: usize = 1002;
const IDM_EXIT: usize = 1003;
const IDM_DISCONNECT: usize = 1004;
const IDM_REFRESH_VIDEO: usize = 2001;
const IDM_FULLSCREEN: usize = 2002;
const IDM_ABOUT: usize = 3001;
const IDM_LANG_BASE: usize = 4000;
const IDM_LANG_MAX: usize = 4099;

const WM_SHOW_CONNECT_DIALOG: u32 = WM_APP + 2;
const WM_NAV_ERROR: u32 = WM_APP + 3;
const WM_PROCESS_EXITED: u32 = WM_APP + 4;

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: HWND,
        dw_attribute: u32,
        pv_attribute: *const core::ffi::c_void,
        cb_attribute: u32,
    ) -> i32;
}

fn apply_dwm_style(hwnd: HWND, rounded: bool) {
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;
    const DWMWCP_DEFAULT: u32 = 0;

    let dark: i32 = 1;
    let corner: u32 = if rounded { DWMWCP_ROUND } else { DWMWCP_DEFAULT };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

struct AppState {
    hwnd: HWND,
    menu: HMENU,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    settings: config::Settings,
    current_url: Option<Url>,
    launcher_mode: bool,
    last_error: Option<String>,
    login_showing: bool,
    showing_error: bool,
    fullscreen: bool,
    saved_style: isize,
    saved_ex_style: isize,
    saved_rect: RECT,
    last_process_exit: Option<Instant>,
    startup_url: Option<Url>,
}

thread_local! {
    static APP: RefCell<Option<Rc<RefCell<AppState>>>> = const { RefCell::new(None) };
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn from_pwstr(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    p.to_string().unwrap_or_default()
}

fn with_app<R>(f: impl FnOnce(&Rc<RefCell<AppState>>) -> R) -> Option<R> {
    APP.with(|cell| cell.borrow().as_ref().map(f))
}

fn get_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(HWND::default()).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return Some(String::new());
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            if text.len() > MAX_CLIPBOARD_BYTES {
                log::write("clipboard read by page: text too large, returned empty");
                return Some(String::new());
            }
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn set_clipboard_text(text: &str) {
    if text.len() > MAX_CLIPBOARD_BYTES {
        return;
    }
    let wide = to_wide_null(text);
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(HWND::default()).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) {
            let dst = GlobalLock(hmem) as *mut u16;
            if !dst.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                let _ = GlobalUnlock(hmem);
                if SetClipboardData(CF_UNICODETEXT, windows::Win32::Foundation::HANDLE(hmem.0))
                    .is_err()
                {
                    let _ = GlobalFree(hmem);
                }
            } else {
                let _ = GlobalFree(hmem);
            }
        }
        let _ = CloseClipboard();
    }
}

fn send_native_paste() {
    // Inject Ctrl+V via SendInput. WH_KEYBOARD_LL ignores LLKHF_INJECTED events,
    // so WebView2 receives a genuine Ctrl+V and triggers a native `paste` event.
    let make_key = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [
        make_key(VK_CONTROL.0, false),
        make_key(VK_V.0, false),
        make_key(VK_V.0, true),
        make_key(VK_CONTROL.0, true),
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn open_externally(url: &Url) {
    let scheme = url.scheme().to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        log::write(&format!("external link not opened: scheme={scheme}"));
        return;
    }
    let op = to_wide_null("open");
    let target = to_wide_null(url.as_str());
    unsafe {
        ShellExecuteW(
            HWND::default(),
            PCWSTR(op.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

fn downloads_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("Downloads")
}

fn unique_download_path(dir: &Path, suggested: &str) -> PathBuf {
    let file_name = Path::new(suggested)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty() && *s != "." && *s != "..")
        .unwrap_or("download");
    let p = Path::new(file_name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("download");
    let ext = p.extension().and_then(|s| s.to_str());
    let mut candidate = dir.join(file_name);
    let mut counter = 1usize;
    while candidate.exists() {
        counter += 1;
        let next = match ext {
            Some(e) if !e.is_empty() => format!("{stem} {counter}.{e}"),
            _ => format!("{stem} {counter}"),
        };
        candidate = dir.join(next);
    }
    candidate
}

fn webview_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(log::log_dir);
    base.join("TailRemoteViewer").join("WebView2")
}

fn eval_script(state: &AppState, script: &str) {
    if let Some(ref wv) = state.webview {
        let wide = to_wide_null(script);
        let handler = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe {
            let _ = wv.ExecuteScript(PCWSTR(wide.as_ptr()), &handler);
        }
    }
}

fn post_json_message(state: &AppState, value: &Value) {
    if let Some(ref wv) = state.webview {
        if let Ok(json) = serde_json::to_string(value) {
            let wide = to_wide_null(&json);
            unsafe {
                let _ = wv.PostWebMessageAsJson(PCWSTR(wide.as_ptr()));
            }
        }
    }
}

fn center_window(hwnd: HWND, logical_w: i32, logical_h: i32) {
    unsafe {
        let mut w = scale_for_hwnd(hwnd, logical_w);
        let mut h = scale_for_hwnd(hwnd, logical_h);
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let (x, y) = if GetMonitorInfoW(monitor, &mut mi).as_bool() {
            let work = mi.rcWork;
            let work_w = (work.right - work.left).max(1);
            let work_h = (work.bottom - work.top).max(1);
            w = w.min(work_w);
            h = h.min(work_h);
            (
                work.left + ((work_w - w) / 2).max(0),
                work.top + ((work_h - h) / 2).max(0),
            )
        } else {
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            w = w.min(sw);
            h = h.min(sh);
            (((sw - w) / 2).max(0), ((sh - h) / 2).max(0))
        };
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
        );
    }
}

fn send_launcher_init(state: &AppState) {
    let loc = state.settings.effective_language();
    let last_input = state
        .current_url
        .as_ref()
        .map(|u| u.as_str().to_string())
        .or_else(|| state.settings.recent_hosts.first().cloned())
        .unwrap_or_default();
    let payload = json!({
        "kind": "launcherInit",
        "version": env!("CARGO_PKG_VERSION"),
        "lang": loc.code,
        "strings": loc.launcher,
        "languages": i18n::available_languages(),
        "recentHosts": state.settings.recent_hosts,
        "lastInput": last_input,
        "error": state.last_error,
    });
    post_json_message(state, &payload);
}

fn set_language(app: &Rc<RefCell<AppState>>, code: &str) {
    let Some(normalized) = i18n::normalize_code(code) else {
        return;
    };
    let loc = i18n::locale(normalized);
    let (hwnd, launcher_mode, fullscreen, new_menu) = {
        let mut s = app.borrow_mut();
        s.settings.language = Some(loc.code.clone());
        config::save_settings(&s.settings);
        let new_menu = build_menu(loc);
        s.menu = new_menu;
        if s.launcher_mode {
            s.last_error = None;
            send_launcher_init(&s);
        }
        (s.hwnd, s.launcher_mode, s.fullscreen, new_menu)
    };
    if !launcher_mode && !fullscreen {
        unsafe {
            let _ = SetMenu(hwnd, new_menu);
        }
    }
}

fn enter_launcher_mode(app: &Rc<RefCell<AppState>>, error: Option<String>) {
    let (hwnd, wv, was_fullscreen, saved_ex_style) = {
        let mut s = app.borrow_mut();
        let was_fs = s.fullscreen;
        let ex_style = s.saved_ex_style;
        s.launcher_mode = true;
        s.fullscreen = false;
        s.login_showing = false;
        s.last_error = error;
        (s.hwnd, s.webview.clone(), was_fs, ex_style)
    };
    key_capture::set_remote_showing(false);
    if was_fullscreen {
        if let Some(ref wv) = wv {
            exit_html_fullscreen(wv);
        }
        unsafe {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, saved_ex_style);
        }
    }
    unsafe {
        let _ = SetMenu(hwnd, HMENU::default());
        SetWindowLongPtrW(
            hwnd,
            GWL_STYLE,
            (WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU).0 as isize,
        );
        let _ = SetWindowTextW(hwnd, PCWSTR(to_wide_null(WINDOW_TITLE).as_ptr()));
    }
    apply_dwm_style(hwnd, true);
    center_window(hwnd, LAUNCHER_W, LAUNCHER_H);
    resize_webview(&app.borrow());
    if let Some(wv) = wv {
        let html_w = to_wide_null(launcher::LAUNCHER_HTML);
        unsafe {
            let _ = wv.NavigateToString(PCWSTR(html_w.as_ptr()));
        }
    }
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
}

fn enter_viewer_mode(app: &Rc<RefCell<AppState>>) {
    let (hwnd, menu) = {
        let mut s = app.borrow_mut();
        if !s.launcher_mode {
            return;
        }
        s.launcher_mode = false;
        s.last_error = None;
        (s.hwnd, s.menu)
    };
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_STYLE, WS_OVERLAPPEDWINDOW.0 as isize);
        let _ = SetMenu(hwnd, menu);
    }
    apply_dwm_style(hwnd, true);
    center_window(hwnd, VIEWER_W, VIEWER_H);
    resize_webview(&app.borrow());
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
    }
}

fn navigate(app: &Rc<RefCell<AppState>>, url: Url) {
    enter_viewer_mode(app);
    let (hwnd, wv) = {
        let mut state = app.borrow_mut();
        config::add_recent_host(&mut state.settings, &url);
        state.current_url = Some(url.clone());
        state.login_showing = false;
        (state.hwnd, state.webview.clone())
    };
    key_capture::set_remote_showing(false);
    let title = format!(
        "{WINDOW_TITLE} — {}",
        url.host_str().unwrap_or_else(|| url.as_str())
    );
    let title_w = to_wide_null(&title);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr()));
    }
    if let Some(wv) = wv {
        let url_w = to_wide_null(url.as_str());
        unsafe {
            let _ = wv.Navigate(PCWSTR(url_w.as_ptr()));
        }
    }
    log::write(&format!("navigating to {}", url.host_str().unwrap_or("?")));
    unsafe {
        let _ = SetForegroundWindow(hwnd);
    }
}

fn reload(app: &Rc<RefCell<AppState>>) {
    let url = app.borrow().current_url.clone();
    if let Some(u) = url {
        navigate(app, u);
    } else {
        let hwnd = app.borrow().hwnd;
        unsafe {
            let _ = PostMessageW(hwnd, WM_SHOW_CONNECT_DIALOG, WPARAM(0), LPARAM(0));
        }
    }
}

fn resize_webview(state: &AppState) {
    if let Some(ref ctrl) = state.controller {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(state.hwnd, &mut rect);
            let _ = ctrl.SetBounds(rect);
        }
    }
}

fn exit_html_fullscreen(wv: &ICoreWebView2) {
    let mut contains = windows::Win32::Foundation::BOOL(0);
    unsafe {
        let _ = wv.ContainsFullScreenElement(&mut contains);
    }
    if contains.as_bool() {
        let script = to_wide_null(
            "if(document.fullscreenElement&&document.exitFullscreen){document.exitFullscreen().catch(function(){});}",
        );
        let handler = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe {
            let _ = wv.ExecuteScript(PCWSTR(script.as_ptr()), &handler);
        }
    }
}

fn set_fullscreen(app: &Rc<RefCell<AppState>>, enter: bool) {
    let (hwnd, menu, launcher_mode, was_fullscreen, saved_style, saved_ex_style, saved_rect, wv) = {
        let s = app.borrow();
        (
            s.hwnd,
            s.menu,
            s.launcher_mode,
            s.fullscreen,
            s.saved_style,
            s.saved_ex_style,
            s.saved_rect,
            s.webview.clone(),
        )
    };
    if was_fullscreen == enter || (enter && launcher_mode) {
        return;
    }
    if enter {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetWindowRect(hwnd, &mut rect);
            let cur_style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let cur_ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                {
                    let mut s = app.borrow_mut();
                    s.saved_rect = rect;
                    s.saved_style = cur_style;
                    s.saved_ex_style = cur_ex_style;
                    s.fullscreen = true;
                }
                let _ = SetMenu(hwnd, HMENU::default());
                let new_style = cur_style & !(WS_OVERLAPPEDWINDOW.0 as isize);
                SetWindowLongPtrW(hwnd, GWL_STYLE, new_style | WS_POPUP.0 as isize);
                let mr = info.rcMonitor;
                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    mr.left,
                    mr.top,
                    mr.right - mr.left,
                    mr.bottom - mr.top,
                    SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
                );
                log::write("entered fullscreen");
            }
        }
    } else {
        app.borrow_mut().fullscreen = false;
        unsafe {
            SetWindowLongPtrW(hwnd, GWL_STYLE, saved_style);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, saved_ex_style);
            if !launcher_mode {
                let _ = SetMenu(hwnd, menu);
            }
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                saved_rect.left,
                saved_rect.top,
                saved_rect.right - saved_rect.left,
                saved_rect.bottom - saved_rect.top,
                SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
            );
            log::write("exited fullscreen");
        }
        if let Some(ref wv) = wv {
            exit_html_fullscreen(wv);
        }
    }
    if let Ok(s) = app.try_borrow() {
        resize_webview(&s);
    }
}

fn toggle_fullscreen(app: &Rc<RefCell<AppState>>) {
    let currently_fullscreen = app.borrow().fullscreen;
    set_fullscreen(app, !currently_fullscreen);
}

fn build_menu(loc: &i18n::Locale) -> HMENU {
    unsafe {
        let menu = CreateMenu().unwrap_or_default();

        let conn_menu = CreatePopupMenu().unwrap_or_default();
        let _ = AppendMenuW(
            conn_menu,
            MF_STRING,
            IDM_CONNECT,
            PCWSTR(to_wide_null(&loc.menu_connect()).as_ptr()),
        );
        let _ = AppendMenuW(
            conn_menu,
            MF_STRING,
            IDM_DISCONNECT,
            PCWSTR(to_wide_null(&loc.menu.disconnect).as_ptr()),
        );
        let _ = AppendMenuW(
            conn_menu,
            MF_STRING,
            IDM_RELOAD,
            PCWSTR(to_wide_null(&loc.menu_reload()).as_ptr()),
        );
        let _ = AppendMenuW(conn_menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(
            conn_menu,
            MF_STRING,
            IDM_EXIT,
            PCWSTR(to_wide_null(&loc.menu_exit()).as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_POPUP,
            conn_menu.0 as usize,
            PCWSTR(to_wide_null(&loc.windows.menu_connection).as_ptr()),
        );

        let view_menu = CreatePopupMenu().unwrap_or_default();
        let _ = AppendMenuW(
            view_menu,
            MF_STRING,
            IDM_REFRESH_VIDEO,
            PCWSTR(to_wide_null(&loc.menu.refresh_video).as_ptr()),
        );
        let _ = AppendMenuW(
            view_menu,
            MF_STRING,
            IDM_FULLSCREEN,
            PCWSTR(to_wide_null(&loc.menu_fullscreen()).as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_POPUP,
            view_menu.0 as usize,
            PCWSTR(to_wide_null(&loc.windows.menu_view).as_ptr()),
        );

        let lang_menu = CreatePopupMenu().unwrap_or_default();
        for (idx, opt) in i18n::available_languages().iter().enumerate() {
            let cmd_id = IDM_LANG_BASE + idx;
            if cmd_id > IDM_LANG_MAX {
                break;
            }
            let flag = if opt.code == loc.code {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING | MF_UNCHECKED
            };
            let _ = AppendMenuW(
                lang_menu,
                flag,
                cmd_id,
                PCWSTR(to_wide_null(opt.name).as_ptr()),
            );
        }
        let _ = AppendMenuW(
            menu,
            MF_POPUP,
            lang_menu.0 as usize,
            PCWSTR(to_wide_null(&loc.windows.menu_language).as_ptr()),
        );

        let help_menu = CreatePopupMenu().unwrap_or_default();
        let chord_text = loc.menu_return_chord(key_capture::RELEASE_CHORD_LABEL);
        let _ = AppendMenuW(
            help_menu,
            MF_STRING | MF_GRAYED,
            0,
            PCWSTR(to_wide_null(&chord_text).as_ptr()),
        );
        let _ = AppendMenuW(help_menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(
            help_menu,
            MF_STRING,
            IDM_ABOUT,
            PCWSTR(to_wide_null(&loc.menu.about).as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_POPUP,
            help_menu.0 as usize,
            PCWSTR(to_wide_null(&loc.windows.menu_help).as_ptr()),
        );

        menu
    }
}

fn show_message(hwnd: HWND, title: &str, text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) {
    let t = to_wide_null(title);
    let m = to_wide_null(text);
    unsafe {
        let _ = MessageBoxW(hwnd, PCWSTR(m.as_ptr()), PCWSTR(t.as_ptr()), flags);
    }
}

fn show_load_error(app: &Rc<RefCell<AppState>>, message: &str) {
    let (hwnd, current_str, lang) = {
        let mut s = app.borrow_mut();
        if s.showing_error {
            return;
        }
        s.showing_error = true;
        key_capture::set_remote_showing(false);
        (
            s.hwnd,
            s.current_url
                .as_ref()
                .map(|u| u.as_str().to_string())
                .unwrap_or_default(),
            s.settings.effective_language(),
        )
    };
    key_capture::begin_suspend("load error dialog");
    let text = lang.load_error_body(&current_str, message);
    let title_w = to_wide_null(&lang.dialog.load_error_title);
    let text_w = to_wide_null(&text);
    let resp = unsafe {
        MessageBoxW(
            hwnd,
            PCWSTR(text_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            MB_YESNOCANCEL | MB_ICONERROR,
        )
    };
    key_capture::end_suspend("load error dialog");
    app.borrow_mut().showing_error = false;
    match resp {
        IDYES => reload(app),
        IDNO => unsafe {
            let _ = PostMessageW(hwnd, WM_SHOW_CONNECT_DIALOG, WPARAM(0), LPARAM(0));
        },
        _ => {}
    }
}

fn prompt_connect(app: &Rc<RefCell<AppState>>) {
    enter_launcher_mode(app, None);
}

fn disconnect(app: &Rc<RefCell<AppState>>) {
    if app.borrow().launcher_mode {
        return;
    }
    enter_launcher_mode(app, None);
}

fn open_logs_folder() {
    let dir = log::log_dir();
    let _ = std::fs::create_dir_all(&dir);
    let op = to_wide_null("open");
    let target = to_wide_null(&dir.to_string_lossy());
    unsafe {
        ShellExecuteW(
            HWND::default(),
            PCWSTR(op.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

fn handle_web_message(app: &Rc<RefCell<AppState>>, raw_json: &str, source_url: &str) {
    let Ok(msg) = serde_json::from_str::<Value>(raw_json) else {
        return;
    };

    let kind = msg.get("kind").and_then(Value::as_str).unwrap_or("");

    // Launcher messages are only accepted while in launcher mode from about:blank / empty origin.
    if kind.starts_with("launcher") {
        let in_launcher = app.borrow().launcher_mode;
        let local_source = source_url.is_empty()
            || source_url.starts_with("about:blank")
            || source_url.starts_with("data:");
        if !in_launcher || !local_source {
            return;
        }
        match kind {
            "launcherReady" => {
                let s = app.borrow();
                send_launcher_init(&s);
            }
            "launcherDrag" => {
                let hwnd = app.borrow().hwnd;
                unsafe {
                    let _ = ReleaseCapture();
                    let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
                }
            }
            "launcherResize" => {
                let edge = msg.get("edge").and_then(Value::as_str).unwrap_or("");
                let hit = match edge {
                    "left" => Some(HTLEFT),
                    "right" => Some(HTRIGHT),
                    "top" => Some(HTTOP),
                    "bottom" => Some(HTBOTTOM),
                    "topLeft" => Some(HTTOPLEFT),
                    "topRight" => Some(HTTOPRIGHT),
                    "bottomLeft" => Some(HTBOTTOMLEFT),
                    "bottomRight" => Some(HTBOTTOMRIGHT),
                    _ => None,
                };
                if let Some(hit) = hit {
                    let hwnd = app.borrow().hwnd;
                    unsafe {
                        let _ = ReleaseCapture();
                        let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(hit as usize), LPARAM(0));
                    }
                }
            }
            "launcherMinimize" => {
                let hwnd = app.borrow().hwnd;
                unsafe {
                    let _ = ShowWindow(hwnd, SW_MINIMIZE);
                }
            }
            "launcherClose" => {
                let hwnd = app.borrow().hwnd;
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
            }
            "launcherOpenLogs" => {
                open_logs_folder();
            }
            "launcherSetLanguage" => {
                if let Some(code) = msg.get("lang").and_then(Value::as_str) {
                    set_language(app, code);
                }
            }
            "launcherRemoveRecent" => {
                if let Some(origin) = msg.get("origin").and_then(Value::as_str) {
                    let mut s = app.borrow_mut();
                    s.settings.recent_hosts.retain(|h| h != origin);
                    config::save_settings(&s.settings);
                    send_launcher_init(&s);
                }
            }
            "launcherConnect" => {
                let raw = msg.get("url").and_then(Value::as_str).unwrap_or("");
                match config::normalize_url(raw) {
                    Some(url) => navigate(app, url),
                    None => {
                        let mut s = app.borrow_mut();
                        let lang = s.settings.effective_language();
                        s.last_error = Some(lang.invalid_address(raw));
                        send_launcher_init(&s);
                    }
                }
            }
            _ => {}
        }
        return;
    }

    // Only accept host-bridge messages from the connected host's origin.
    let origin_ok = {
        let s = app.borrow();
        if s.launcher_mode {
            false
        } else {
            match (s.current_url.as_ref(), Url::parse(source_url).ok()) {
                (Some(cur), Some(src)) => config::is_same_origin(cur, &src),
                _ => false,
            }
        }
    };
    if !origin_ok {
        return;
    }

    match kind {
        "state" => {
            if let Some(remote) = msg.get("remote").and_then(Value::as_bool) {
                key_capture::set_remote_showing(remote);
            }
            let login = msg.get("login").and_then(Value::as_bool).unwrap_or(false);
            let was_login = {
                let mut s = app.borrow_mut();
                let prev = s.login_showing;
                s.login_showing = login;
                prev
            };
            if login {
                let s = app.borrow();
                eval_script(&s, scripts::FOCUS_LOGIN_SCRIPT);
                log::write("login form shown");
            } else if was_login {
                let s = app.borrow();
                eval_script(&s, scripts::BLUR_LOGIN_SCRIPT);
            }
        }
        "clipboardWrite" => {
            if let Some(text) = msg.get("text").and_then(Value::as_str) {
                set_clipboard_text(text);
            }
        }
        "clipboardRead" => {
            let id = msg.get("id").and_then(Value::as_u64).unwrap_or(0);
            let reply = if !key_capture::remote_in_front() {
                log::write("clipboard read by page: refused, remote screen not in front");
                json!({ "kind": "clipboardReadReply", "id": id, "error": "NotAllowedError" })
            } else if let Some(text) = get_clipboard_text() {
                log::write(&format!("clipboard read by page: {} bytes", text.len()));
                json!({ "kind": "clipboardReadReply", "id": id, "text": text })
            } else {
                json!({ "kind": "clipboardReadReply", "id": id, "text": "" })
            };
            let s = app.borrow();
            post_json_message(&s, &reply);
        }
        "stats" => {
            if let Some(line) = msg.get("line").and_then(Value::as_str) {
                let truncated: String = line.chars().take(1200).collect();
                log::write(&format!("stream {truncated}"));
            }
        }
        _ => {}
    }
}

fn setup_webview(app: Rc<RefCell<AppState>>) {
    let hwnd = app.borrow().hwnd;
    let data_dir = webview_data_dir();
    let _ = std::fs::create_dir_all(&data_dir);
    let data_dir_w = to_wide_null(&data_dir.to_string_lossy());

    let app_for_env = app.clone();
    let env_handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |err, env: Option<ICoreWebView2Environment>| {
            if let Err(e) = err {
                log::write(&format!("WebView2 environment failed: {e}"));
                let lang = app_for_env.borrow().settings.effective_language();
                show_message(
                    hwnd,
                    &lang.windows.webview_init_error_title,
                    &lang.webview_init_error_body(&e.to_string()),
                    MB_OK | MB_ICONERROR,
                );
                return Ok(());
            }
            let Some(env) = env else {
                return Ok(());
            };
            let app_for_ctrl = app_for_env.clone();
            let ctrl_handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                move |err, ctrl: Option<ICoreWebView2Controller>| {
                    if let Err(e) = err {
                        log::write(&format!("WebView2 controller failed: {e}"));
                        return Ok(());
                    }
                    let Some(ctrl) = ctrl else {
                        return Ok(());
                    };
                    let Ok(wv) = (unsafe { ctrl.CoreWebView2() }) else {
                        return Ok(());
                    };

                    if let Ok(settings) = unsafe { wv.Settings() } {
                        unsafe {
                            let _ = settings.SetAreDefaultScriptDialogsEnabled(true);
                            let _ = settings.SetIsStatusBarEnabled(false);
                            if let Ok(settings3) = settings.cast::<ICoreWebView2Settings3>() {
                                let _ = settings3.SetAreBrowserAcceleratorKeysEnabled(false);
                            }
                        }
                    }

                    // Inject scripts before page scripts run.
                    for script in [
                        scripts::STREAM_MONITOR_SCRIPT,
                        scripts::CLIPBOARD_SCRIPT,
                        scripts::STATE_SCRIPT,
                    ] {
                        let w = to_wide_null(script);
                        unsafe {
                            let _ = wv.AddScriptToExecuteOnDocumentCreated(PCWSTR(w.as_ptr()), None);
                        }
                    }

                    // ContainsFullScreenElementChanged: sync HTML element fullscreen with window fullscreen
                    {
                        let app_cb = app_for_ctrl.clone();
                        let handler = ContainsFullScreenElementChangedEventHandler::create(Box::new(
                            move |sender: Option<ICoreWebView2>, _| {
                                let Some(sender) = sender else {
                                    return Ok(());
                                };
                                let mut contains = windows::Win32::Foundation::BOOL(0);
                                unsafe {
                                    let _ = sender.ContainsFullScreenElement(&mut contains);
                                }
                                let in_launcher = app_cb.borrow().launcher_mode;
                                if !in_launcher {
                                    let enter = contains.as_bool();
                                    log::write(&format!(
                                        "webview fullscreen element changed: {enter}"
                                    ));
                                    set_fullscreen(&app_cb, enter);
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = wv.add_ContainsFullScreenElementChanged(&handler, &mut token);
                        }
                    }

                    // AcceleratorKeyPressed: handle F11 to toggle fullscreen when keyboard is not captured
                    {
                        let app_cb = app_for_ctrl.clone();
                        let handler = AcceleratorKeyPressedEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2AcceleratorKeyPressedEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                                let mut vk = 0u32;
                                let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                                unsafe {
                                    let _ = args.KeyEventKind(&mut kind);
                                    let _ = args.VirtualKey(&mut vk);
                                    let _ = args.PhysicalKeyStatus(&mut status);
                                }
                                let is_down = kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                                    || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN;
                                if is_down
                                    && !status.WasKeyDown.as_bool()
                                    && vk == VK_F11.0 as u32
                                    && !app_cb.borrow().launcher_mode
                                {
                                    toggle_fullscreen(&app_cb);
                                    unsafe {
                                        let _ = args.SetHandled(true);
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = ctrl.add_AcceleratorKeyPressed(&handler, &mut token);
                        }
                    }

                    // WebMessageReceived
                    {
                        let app_cb = app_for_ctrl.clone();
                        let handler = WebMessageReceivedEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2WebMessageReceivedEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut src_p = PWSTR::null();
                                let mut msg_p = PWSTR::null();
                                unsafe {
                                    let _ = args.Source(&mut src_p);
                                    let _ = args.WebMessageAsJson(&mut msg_p);
                                    let src = from_pwstr(src_p);
                                    let msg = from_pwstr(msg_p);
                                    CoTaskMemFree(Some(src_p.0 as *const _));
                                    CoTaskMemFree(Some(msg_p.0 as *const _));
                                    handle_web_message(&app_cb, &msg, &src);
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = wv.add_WebMessageReceived(&handler, &mut token);
                        }
                    }

                    // NavigationStarting: keep external links in default browser
                    {
                        let app_cb = app_for_ctrl.clone();
                        let handler = NavigationStartingEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2NavigationStartingEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut uri_p = PWSTR::null();
                                let uri = unsafe {
                                    let _ = args.Uri(&mut uri_p);
                                    let s = from_pwstr(uri_p);
                                    CoTaskMemFree(Some(uri_p.0 as *const _));
                                    s
                                };
                                if let Ok(url) = Url::parse(&uri) {
                                    let scheme = url.scheme().to_ascii_lowercase();
                                    let same = {
                                        let s = app_cb.borrow();
                                        s.current_url
                                            .as_ref()
                                            .is_none_or(|cur| config::is_same_origin(cur, &url))
                                    };
                                    if matches!(scheme.as_str(), "about" | "blob" | "data") || same {
                                        key_capture::set_remote_showing(false);
                                        app_cb.borrow_mut().login_showing = false;
                                        log::write(&format!(
                                            "navigation started: {}",
                                            url.host_str().unwrap_or("?")
                                        ));
                                    } else {
                                        open_externally(&url);
                                        unsafe {
                                            let _ = args.SetCancel(true);
                                        }
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = wv.add_NavigationStarting(&handler, &mut token);
                        }
                    }

                    // NewWindowRequested: open externally in default browser
                    {
                        let handler = NewWindowRequestedEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2NewWindowRequestedEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut uri_p = PWSTR::null();
                                let uri = unsafe {
                                    let _ = args.Uri(&mut uri_p);
                                    let s = from_pwstr(uri_p);
                                    CoTaskMemFree(Some(uri_p.0 as *const _));
                                    s
                                };
                                if let Ok(url) = Url::parse(&uri) {
                                    open_externally(&url);
                                }
                                unsafe {
                                    let _ = args.SetHandled(true);
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = wv.add_NewWindowRequested(&handler, &mut token);
                        }
                    }

                    // DownloadStarting: save directly into Downloads folder
                    {
                        let handler = DownloadStartingEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2DownloadStartingEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut path_p = PWSTR::null();
                                let suggested = unsafe {
                                    let _ = args.ResultFilePath(&mut path_p);
                                    let s = from_pwstr(path_p);
                                    CoTaskMemFree(Some(path_p.0 as *const _));
                                    s
                                };
                                let dest = unique_download_path(&downloads_dir(), &suggested);
                                let dest_w = to_wide_null(&dest.to_string_lossy());
                                unsafe {
                                    let _ = args.SetResultFilePath(PCWSTR(dest_w.as_ptr()));
                                    let _ = args.SetHandled(true);
                                }
                                log::write(&format!("download started: {}", dest.display()));
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        if let Ok(wv4) = wv.cast::<ICoreWebView2_4>() {
                            unsafe {
                                let _ = wv4.add_DownloadStarting(&handler, &mut token);
                            }
                        }
                    }

                    // NavigationCompleted: report errors
                    {
                        let app_cb = app_for_ctrl.clone();
                        let handler = NavigationCompletedEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2NavigationCompletedEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut ok = windows::Win32::Foundation::BOOL(0);
                                unsafe {
                                    let _ = args.IsSuccess(&mut ok);
                                }
                                if !ok.as_bool() {
                                    let mut status = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                                    unsafe {
                                        let _ = args.WebErrorStatus(&mut status);
                                    }
                                    log::write(&format!("navigation failed: status={}", status.0));
                                    let hwnd = app_cb.borrow().hwnd;
                                    unsafe {
                                        let _ = PostMessageW(
                                            hwnd,
                                            WM_NAV_ERROR,
                                            WPARAM(status.0 as usize),
                                            LPARAM(0),
                                        );
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = wv.add_NavigationCompleted(&handler, &mut token);
                        }
                    }

                    // ProcessFailed: reload once on renderer crash
                    {
                        let app_cb = app_for_ctrl.clone();
                        let handler = ProcessFailedEventHandler::create(Box::new(
                            move |_, args: Option<ICoreWebView2ProcessFailedEventArgs>| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
                                unsafe {
                                    let _ = args.ProcessFailedKind(&mut kind);
                                }
                                log::write(&format!("webview process failed kind={}", kind.0));
                                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                                    key_capture::set_remote_showing(false);
                                    let hwnd = app_cb.borrow().hwnd;
                                    unsafe {
                                        let _ = PostMessageW(
                                            hwnd,
                                            WM_PROCESS_EXITED,
                                            WPARAM(0),
                                            LPARAM(0),
                                        );
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut token = Default::default();
                        unsafe {
                            let _ = wv.add_ProcessFailed(&handler, &mut token);
                        }
                    }

                    let startup = {
                        let mut s = app_for_ctrl.borrow_mut();
                        s.controller = Some(ctrl);
                        s.webview = Some(wv);
                        resize_webview(&s);
                        s.startup_url.take()
                    };

                    log::write("WebView2 initialized");
                    if let Some(url) = startup {
                        navigate(&app_for_ctrl, url);
                    } else {
                        enter_launcher_mode(&app_for_ctrl, None);
                    }
                    Ok(())
                },
            ));
            unsafe {
                let _ = env.CreateCoreWebView2Controller(hwnd, &ctrl_handler);
            }
            Ok(())
        },
    ));

    unsafe {
        let _ = CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR(data_dir_w.as_ptr()),
            None,
            &env_handler,
        );
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            log::write("main window created");
            return LRESULT(0);
        }
        WM_GETMINMAXINFO => {
            if lparam.0 != 0 {
                let info = &mut *(lparam.0 as *mut MINMAXINFO);
                let in_launcher = APP
                    .with(|cell| {
                        cell.borrow()
                            .as_ref()
                            .and_then(|app| app.try_borrow().ok().map(|s| s.launcher_mode))
                    })
                    .unwrap_or(false);
                if in_launcher {
                    info.ptMinTrackSize.x = scale_for_hwnd(hwnd, LAUNCHER_MIN_W);
                    info.ptMinTrackSize.y = scale_for_hwnd(hwnd, LAUNCHER_MIN_H);
                } else {
                    info.ptMinTrackSize.x = scale_for_hwnd(hwnd, VIEWER_MIN_W);
                    info.ptMinTrackSize.y = scale_for_hwnd(hwnd, VIEWER_MIN_H);
                }
            }
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            if lparam.0 != 0 {
                let rect = &*(lparam.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    rect.left,
                    rect.top,
                    rect.right - rect.left,
                    rect.bottom - rect.top,
                    SWP_NOZORDER | SWP_NOOWNERZORDER,
                );
            }
            return LRESULT(0);
        }
        WM_SIZE => {
            with_app(|app| {
                if let Ok(s) = app.try_borrow() {
                    resize_webview(&s);
                }
                let minimized = IsIconic(hwnd).as_bool();
                key_capture::set_viewer_focused(!minimized);
            });
            return LRESULT(0);
        }
        WM_ACTIVATE => {
            let active = (wparam.0 & 0xFFFF) != 0;
            let minimized = IsIconic(hwnd).as_bool();
            key_capture::set_app_active(active && !minimized);
            key_capture::set_viewer_focused(active && !minimized);
            if active && !minimized {
                with_app(|app| {
                    if let Ok(s) = app.try_borrow() {
                        if s.login_showing {
                            eval_script(&s, scripts::FOCUS_LOGIN_SCRIPT);
                        }
                    }
                });
            }
            return LRESULT(0);
        }
        WM_SETFOCUS => {
            key_capture::set_viewer_focused(!IsIconic(hwnd).as_bool());
            return LRESULT(0);
        }
        WM_KILLFOCUS => {
            // Do not disarm just because focus moved into WebView2's child HWND.
            return LRESULT(0);
        }
        key_capture::WM_CAPTURE_ACTION => {
            let actions = key_capture::drain_actions();
            with_app(|app| {
                for action in actions {
                    match action {
                        key_capture::CaptureAction::RunScript(script) => {
                            let s = app.borrow();
                            eval_script(&s, &script);
                        }
                        key_capture::CaptureAction::NativePaste => {
                            send_native_paste();
                        }
                        key_capture::CaptureAction::ReleaseToWindows => {
                            let is_fullscreen = app.borrow().fullscreen;
                            if is_fullscreen {
                                log::write("release chord in fullscreen: exiting fullscreen");
                                set_fullscreen(app, false);
                            } else {
                                let _ = ShowWindow(hwnd, SW_MINIMIZE);
                            }
                        }
                    }
                }
            });
            return LRESULT(0);
        }
        WM_SHOW_CONNECT_DIALOG => {
            with_app(prompt_connect);
            return LRESULT(0);
        }
        WM_NAV_ERROR => {
            let code = wparam.0 as i32;
            with_app(|app| {
                let lang = app.borrow().settings.effective_language();
                show_load_error(app, &lang.connection_error_code(code));
            });
            return LRESULT(0);
        }
        WM_PROCESS_EXITED => {
            with_app(|app| {
                let again = {
                    let mut s = app.borrow_mut();
                    let now = Instant::now();
                    let prev = s.last_process_exit.replace(now);
                    prev.is_some_and(|t| now.duration_since(t).as_secs() < 15)
                };
                if again {
                    let lang = app.borrow().settings.effective_language();
                    show_load_error(app, &lang.dialog.process_exited_repeatedly);
                } else {
                    log::write("web content process exited, reloading");
                    reload(app);
                }
            });
            return LRESULT(0);
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            match id {
                IDM_CONNECT => {
                    with_app(prompt_connect);
                }
                IDM_DISCONNECT => {
                    with_app(disconnect);
                }
                IDM_RELOAD => {
                    with_app(reload);
                }
                IDM_EXIT => {
                    let _ = DestroyWindow(hwnd);
                }
                IDM_REFRESH_VIDEO => {
                    log::write("manual video refresh requested");
                    with_app(|app| {
                        let s = app.borrow();
                        eval_script(
                            &s,
                            "window.dispatchEvent(new Event('trv-refresh-video'))",
                        );
                    });
                }
                IDM_FULLSCREEN => {
                    with_app(toggle_fullscreen);
                }
                IDM_LANG_BASE..=IDM_LANG_MAX => {
                    let idx = id - IDM_LANG_BASE;
                    let langs = i18n::available_languages();
                    if let Some(opt) = langs.get(idx) {
                        with_app(|app| set_language(app, opt.code));
                    }
                }
                IDM_ABOUT => {
                    with_app(|app| {
                        let lang = app.borrow().settings.effective_language();
                        let text = lang.about_text(
                            env!("CARGO_PKG_VERSION"),
                            key_capture::RELEASE_CHORD_LABEL,
                            &log::log_path().display().to_string(),
                        );
                        show_message(hwnd, &lang.menu.about, &text, MB_OK | MB_ICONINFORMATION);
                    });
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_CLOSE => {
            let in_launcher = with_app(|app| app.borrow().launcher_mode).unwrap_or(true);
            if in_launcher {
                let _ = DestroyWindow(hwnd);
            } else {
                log::write("viewer window closed: returning to launcher");
                with_app(|app| enter_launcher_mode(app, None));
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            key_capture::uninstall();
            with_app(|app| {
                let mut s = app.borrow_mut();
                if let Some(ctrl) = s.controller.take() {
                    let _ = ctrl.Close();
                }
                s.webview = None;
            });
            PostQuitMessage(0);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn startup_url_from_args() -> Option<Url> {
    for arg in std::env::args().skip(1) {
        if arg.starts_with('-') {
            continue;
        }
        if let Some(url) = config::normalize_url(&arg) {
            return Some(url);
        }
    }
    None
}

fn main() {
    log::start();
    std::panic::set_hook(Box::new(|info| {
        log::write(&format!("PANIC: {info}"));
        log::flush();
    }));
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let settings = config::load_settings();
    let startup_url = startup_url_from_args();
    let start_in_launcher = startup_url.is_none();
    let menu = build_menu(settings.effective_language());

    let hwnd = unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let icon_big = LoadImageW(
            hinst,
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_DEFAULTCOLOR,
        )
        .ok()
        .map(|h| HICON(h.0))
        .unwrap_or_default();
        let icon_small = LoadImageW(
            hinst,
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )
        .ok()
        .map(|h| HICON(h.0))
        .unwrap_or_default();
        let class_w = to_wide_null(CLASS_NAME);
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            hIcon: icon_big,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH(
                (windows::Win32::Graphics::Gdi::COLOR_WINDOW.0 + 1) as *mut _,
            ),
            lpszClassName: PCWSTR(class_w.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let (style, logical_w, logical_h, initial_menu) = if start_in_launcher {
            (WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU, LAUNCHER_W, LAUNCHER_H, HMENU::default())
        } else {
            (WS_OVERLAPPEDWINDOW, VIEWER_W, VIEWER_H, menu)
        };
        let w = scale_for_system(logical_w);
        let h = scale_for_system(logical_h);
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let x = ((sw - w) / 2).max(0);
        let y = ((sh - h) / 2).max(0);

        let hwnd = CreateWindowExW(
            Default::default(),
            PCWSTR(class_w.as_ptr()),
            PCWSTR(to_wide_null(WINDOW_TITLE).as_ptr()),
            style,
            x,
            y,
            w,
            h,
            HWND::default(),
            initial_menu,
            hinst,
            None,
        )
        .expect("failed to create main window");
        if !icon_big.is_invalid() {
            SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon_big.0 as isize));
        }
        if !icon_small.is_invalid() {
            SendMessageW(
                hwnd,
                WM_SETICON,
                WPARAM(ICON_SMALL as usize),
                LPARAM(icon_small.0 as isize),
            );
        }
        hwnd
    };
    apply_dwm_style(hwnd, true);

    let app = Rc::new(RefCell::new(AppState {
        hwnd,
        menu,
        controller: None,
        webview: None,
        settings,
        current_url: None,
        launcher_mode: start_in_launcher,
        last_error: None,
        login_showing: false,
        showing_error: false,
        fullscreen: false,
        saved_style: 0,
        saved_ex_style: 0,
        saved_rect: RECT::default(),
        last_process_exit: None,
        startup_url,
    }));

    APP.with(|cell| *cell.borrow_mut() = Some(app.clone()));

    key_capture::install(hwnd);

    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
    key_capture::set_app_active(true);
    key_capture::set_viewer_focused(true);

    setup_webview(app);

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }

    key_capture::uninstall();
    log::flush();
}
