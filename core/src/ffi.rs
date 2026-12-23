use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::ptr;

use serde::Serialize;
use url::Url;

use crate::key_router::mac::{
    self as mac_router, Event as MacEvent, Forward as MacForward, MacKeyRouter,
    Outcome as MacOutcome,
};
use crate::{config, i18n, log, scripts};

fn cstr_to_str<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(p) }.to_str().ok()
}

fn to_c_string(s: String) -> *mut c_char {
    CString::new(s).map(CString::into_raw).unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn trv_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

// ---------------------------------------------------------------------------
// Logging
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn trv_log_start() {
    log::start();
}

#[no_mangle]
pub unsafe extern "C" fn trv_log_write(message: *const c_char) {
    if let Some(msg) = cstr_to_str(message) {
        log::write(msg);
    }
}

#[no_mangle]
pub extern "C" fn trv_log_flush() {
    log::flush();
}

#[no_mangle]
pub extern "C" fn trv_log_path() -> *mut c_char {
    to_c_string(log::log_path().to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------
// URL / origin helpers
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn trv_normalize_url(raw: *const c_char) -> *mut c_char {
    let Some(raw) = cstr_to_str(raw) else {
        return ptr::null_mut();
    };
    match config::normalize_url(raw) {
        Some(url) => to_c_string(url.into()),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_origin_string(raw: *const c_char) -> *mut c_char {
    let Some(raw) = cstr_to_str(raw) else {
        return ptr::null_mut();
    };
    let Ok(url) = Url::parse(raw) else {
        return ptr::null_mut();
    };
    match config::origin_string(&url) {
        Some(origin) => to_c_string(origin),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_is_same_origin(a: *const c_char, b: *const c_char) -> bool {
    let (Some(a), Some(b)) = (cstr_to_str(a), cstr_to_str(b)) else {
        return false;
    };
    let (Ok(ua), Ok(ub)) = (Url::parse(a), Url::parse(b)) else {
        return false;
    };
    config::is_same_origin(&ua, &ub)
}

// ---------------------------------------------------------------------------
// Localization (i18n)
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn trv_detect_language() -> *mut c_char {
    to_c_string(i18n::detect_system().to_string())
}

#[no_mangle]
pub unsafe extern "C" fn trv_normalize_language(code: *const c_char) -> *mut c_char {
    let Some(code) = cstr_to_str(code) else {
        return ptr::null_mut();
    };
    match i18n::normalize_code(code) {
        Some(norm) => to_c_string(norm.to_string()),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn trv_available_languages_json() -> *mut c_char {
    match serde_json::to_string(&i18n::available_languages()) {
        Ok(json) => to_c_string(json),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_locale_json(code: *const c_char) -> *mut c_char {
    let code = cstr_to_str(code).unwrap_or(i18n::DEFAULT_LANGUAGE);
    match serde_json::to_string(i18n::locale(code)) {
        Ok(json) => to_c_string(json),
        Err(_) => ptr::null_mut(),
    }
}

// ---------------------------------------------------------------------------
// macOS KeyRouter
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct FfiMacForward {
    code: &'static str,
    key: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    shifted_key: Option<&'static str>,
    legacy_key_code: u32,
    location: u32,
    down: bool,
    is_repeat: bool,
}

impl From<MacForward> for FfiMacForward {
    fn from(f: MacForward) -> Self {
        Self {
            code: f.entry.code,
            key: f.entry.key,
            shifted_key: f.entry.shifted_key,
            legacy_key_code: f.entry.legacy_key_code,
            location: f.entry.location,
            down: f.down,
            is_repeat: f.is_repeat,
        }
    }
}

#[derive(Serialize)]
struct FfiMacOutcome {
    consume: bool,
    forwards: Vec<FfiMacForward>,
    release: bool,
    native_paste: bool,
}

impl From<MacOutcome> for FfiMacOutcome {
    fn from(o: MacOutcome) -> Self {
        Self {
            consume: o.consume,
            forwards: o.forwards.into_iter().map(Into::into).collect(),
            release: o.release,
            native_paste: o.native_paste,
        }
    }
}

/// Event kinds for `trv_mac_router_route`:
/// - 0: KeyDown (value = key_code, is_repeat)
/// - 1: KeyUp (value = key_code)
/// - 2: FlagsChanged (value = key_code)
/// - 3: Media (value = nx_key, down, is_repeat)
#[no_mangle]
pub extern "C" fn trv_mac_router_new() -> *mut MacKeyRouter {
    Box::into_raw(Box::new(MacKeyRouter::new()))
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_free(router: *mut MacKeyRouter) {
    if !router.is_null() {
        drop(unsafe { Box::from_raw(router) });
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_set_armed(router: *mut MacKeyRouter, armed: bool) {
    if let Some(r) = unsafe { router.as_mut() } {
        r.set_armed(armed);
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_armed(router: *const MacKeyRouter) -> bool {
    unsafe { router.as_ref() }.is_some_and(MacKeyRouter::armed)
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_set_caps_lock_remapped(
    router: *mut MacKeyRouter,
    remapped: bool,
) {
    if let Some(r) = unsafe { router.as_mut() } {
        r.caps_lock_remapped = remapped;
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_forget_swallowed(router: *mut MacKeyRouter) {
    if let Some(r) = unsafe { router.as_mut() } {
        r.forget_swallowed_keys();
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_route_json(
    router: *mut MacKeyRouter,
    event_kind: c_int,
    code: i64,
    down: bool,
    is_repeat: bool,
    raw_flags: u64,
) -> *mut c_char {
    let Some(r) = (unsafe { router.as_mut() }) else {
        return ptr::null_mut();
    };
    let event = match event_kind {
        0 => MacEvent::KeyDown {
            key_code: code,
            is_repeat,
        },
        1 => MacEvent::KeyUp { key_code: code },
        2 => MacEvent::FlagsChanged { key_code: code },
        3 => MacEvent::Media {
            nx_key: code as i32,
            down,
            is_repeat,
        },
        _ => return ptr::null_mut(),
    };
    let outcome: FfiMacOutcome = r.route(event, raw_flags).into();
    match serde_json::to_string(&outcome) {
        Ok(json) => to_c_string(json),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_release_held_keys_json(
    router: *mut MacKeyRouter,
) -> *mut c_char {
    let Some(r) = (unsafe { router.as_mut() }) else {
        return ptr::null_mut();
    };
    let forwards: Vec<FfiMacForward> = r
        .release_held_keys()
        .into_iter()
        .map(Into::into)
        .collect();
    match serde_json::to_string(&forwards) {
        Ok(json) => to_c_string(json),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_is_tracking(
    router: *const MacKeyRouter,
    event_kind: c_int,
    code: i64,
    down: bool,
    is_repeat: bool,
) -> bool {
    let Some(r) = (unsafe { router.as_ref() }) else {
        return false;
    };
    let event = match event_kind {
        0 => MacEvent::KeyDown {
            key_code: code,
            is_repeat,
        },
        1 => MacEvent::KeyUp { key_code: code },
        2 => MacEvent::FlagsChanged { key_code: code },
        3 => MacEvent::Media {
            nx_key: code as i32,
            down,
            is_repeat,
        },
        _ => return false,
    };
    r.is_tracking(event)
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_is_caps_lock_stand_in(
    router: *const MacKeyRouter,
    key_code: i64,
) -> bool {
    unsafe { router.as_ref() }.is_some_and(|r| r.is_caps_lock_stand_in(key_code))
}

#[no_mangle]
pub extern "C" fn trv_mac_router_caps_lock_stand_in_key_code() -> i64 {
    mac_router::CAPS_LOCK_STAND_IN_KEY_CODE
}

/// Returns `-1` for non-modifier keys, `0` for up, `1` for down.
#[no_mangle]
pub extern "C" fn trv_mac_router_modifier_is_down(
    key_code: i64,
    raw_flags: u64,
    was_down: bool,
) -> c_int {
    match MacKeyRouter::modifier_is_down(key_code, raw_flags, was_down) {
        Some(true) => 1,
        Some(false) => 0,
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn trv_dispatch_function() -> *mut c_char {
    to_c_string(scripts::DISPATCH_FUNCTION.to_string())
}

#[no_mangle]
pub extern "C" fn trv_focus_login_script() -> *mut c_char {
    to_c_string(scripts::FOCUS_LOGIN_SCRIPT.to_string())
}

#[no_mangle]
pub extern "C" fn trv_blur_login_script() -> *mut c_char {
    to_c_string(scripts::BLUR_LOGIN_SCRIPT.to_string())
}

/// Looks up a single localized string by section and key.
/// Returns NULL if not found.
#[no_mangle]
pub unsafe extern "C" fn trv_locale_string(
    code: *const c_char,
    section: *const c_char,
    key: *const c_char,
) -> *mut c_char {
    let (Some(section), Some(key)) = (cstr_to_str(section), cstr_to_str(key)) else {
        return ptr::null_mut();
    };
    let code = cstr_to_str(code).unwrap_or(i18n::DEFAULT_LANGUAGE);
    let value = serde_json::to_value(i18n::locale(code)).ok();
    let found = value
        .as_ref()
        .and_then(|v| v.get(section))
        .and_then(|s| s.get(key))
        .and_then(|k| k.as_str())
        .map(str::to_owned);
    match found {
        Some(text) => to_c_string(text),
        None => {
            let fallback = serde_json::to_value(i18n::locale(i18n::DEFAULT_LANGUAGE)).ok();
            let fb = fallback
                .as_ref()
                .and_then(|v| v.get(section))
                .and_then(|s| s.get(key))
                .and_then(|k| k.as_str())
                .map(str::to_owned);
            match fb {
                Some(text) => to_c_string(text),
                None => ptr::null_mut(),
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn trv_mac_router_forward_js(
    code: *const c_char,
    key: *const c_char,
    shifted_key: *const c_char,
    legacy_key_code: u32,
    location: u32,
    down: bool,
    is_repeat: bool,
    raw_flags: u64,
) -> *mut c_char {
    let (Some(code), Some(key)) = (cstr_to_str(code), cstr_to_str(key)) else {
        return ptr::null_mut();
    };
    let shift = (raw_flags & mac_router::flags::SHIFT) != 0;
    let effective_key = if shift {
        cstr_to_str(shifted_key).unwrap_or(key)
    } else {
        key
    };
    let payload = serde_json::json!({
        "type": if down { "keydown" } else { "keyup" },
        "code": code,
        "key": effective_key,
        "keyCode": legacy_key_code,
        "location": location,
        "repeat": is_repeat,
        "meta": (raw_flags & mac_router::flags::COMMAND) != 0,
        "ctrl": (raw_flags & mac_router::flags::CONTROL) != 0,
        "alt": (raw_flags & mac_router::flags::OPTION) != 0,
        "shift": shift,
        "caps": (raw_flags & mac_router::flags::CAPS_LOCK) != 0,
    });
    match serde_json::to_string(&payload) {
        Ok(json) => to_c_string(format!("{}({json});", scripts::DISPATCH_FUNCTION)),
        Err(_) => ptr::null_mut(),
    }
}
