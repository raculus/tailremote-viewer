use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};

use serde::Serialize;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CAPITAL};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT,
    LLKHF_EXTENDED, LLKHF_INJECTED, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
    WM_SYSKEYUP,
};

use crate::key_map::{self, KeyId};
use crate::key_router::{Forward, KeyRouter, Modifiers};
use crate::log;
use crate::scripts::DISPATCH_FUNCTION;

pub const RELEASE_CHORD_LABEL: &str = "Ctrl+Alt+Shift+Esc";
pub const WM_CAPTURE_ACTION: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;

#[derive(Debug)]
pub enum CaptureAction {
    RunScript(String),
    NativePaste,
    ReleaseToWindows,
}

#[derive(Debug, Default)]
struct ModifierTrack {
    lctrl: bool,
    rctrl: bool,
    lalt: bool,
    ralt: bool,
    lshift: bool,
    rshift: bool,
    lwin: bool,
    rwin: bool,
}

impl ModifierTrack {
    fn update(&mut self, vk: u32, down: bool) {
        match vk {
            0xA2 => self.lctrl = down,
            0xA3 => self.rctrl = down,
            0xA4 => self.lalt = down,
            0xA5 => self.ralt = down,
            0xA0 => self.lshift = down,
            0xA1 => self.rshift = down,
            0x5B => self.lwin = down,
            0x5C => self.rwin = down,
            _ => {}
        }
    }

    fn current(&self) -> Modifiers {
        let caps = unsafe { (GetKeyState(VK_CAPITAL.0 as i32) & 1) != 0 };
        Modifiers {
            ctrl: self.lctrl || self.rctrl,
            alt: self.lalt || self.ralt,
            shift: self.lshift || self.rshift,
            meta: self.lwin || self.rwin,
            caps,
        }
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

struct CaptureState {
    hwnd: HWND,
    hook: HHOOK,
    router: KeyRouter,
    mods: ModifierTrack,
    app_active: bool,
    viewer_focused: bool,
    remote_showing: bool,
    released: bool,
    suspend_count: usize,
    logged_down: BTreeSet<KeyId>,
    queue: VecDeque<CaptureAction>,
}

impl Default for CaptureState {
    fn default() -> Self {
        Self {
            hwnd: HWND::default(),
            hook: HHOOK::default(),
            router: KeyRouter::new(),
            mods: ModifierTrack::default(),
            app_active: false,
            viewer_focused: false,
            remote_showing: false,
            released: false,
            suspend_count: 0,
            logged_down: BTreeSet::new(),
            queue: VecDeque::new(),
        }
    }
}

thread_local! {
    static STATE: RefCell<CaptureState> = RefCell::new(CaptureState::default());
}

#[derive(Serialize)]
struct KeyPayload<'a> {
    #[serde(rename = "type")]
    event_type: &'a str,
    code: &'a str,
    key: &'a str,
    #[serde(rename = "keyCode")]
    key_code: u32,
    location: u32,
    repeat: bool,
    meta: bool,
    ctrl: bool,
    alt: bool,
    shift: bool,
    caps: bool,
}

fn format_forward_script(forward: &Forward) -> Option<String> {
    let entry = &forward.entry;
    let shift = forward.modifiers.shift;
    let key = if shift {
        entry.shifted_key.unwrap_or(entry.key)
    } else {
        entry.key
    };
    let payload = KeyPayload {
        event_type: if forward.down { "keydown" } else { "keyup" },
        code: entry.code,
        key,
        key_code: entry.legacy_key_code,
        location: entry.location,
        repeat: forward.is_repeat,
        meta: forward.modifiers.meta,
        ctrl: forward.modifiers.ctrl,
        alt: forward.modifiers.alt,
        shift,
        caps: forward.modifiers.caps,
    };
    let json = serde_json::to_string(&payload).ok()?;
    Some(format!("{DISPATCH_FUNCTION}({json});"))
}

fn should_log(key: KeyId, down: bool, mods: Modifiers, logged_down: &mut BTreeSet<KeyId>) -> bool {
    let chord = mods.ctrl || mods.meta || mods.alt;
    if key_map::is_modifier_vk(key.vk) || key_map::is_media_vk(key.vk) {
        return true;
    }
    if down {
        if chord {
            logged_down.insert(key);
        }
        chord
    } else {
        logged_down.remove(&key) || chord
    }
}

fn enqueue_forwards(state: &mut CaptureState, forwards: &[Forward]) {
    for f in forwards {
        if let Some(script) = format_forward_script(f) {
            state.queue.push_back(CaptureAction::RunScript(script));
        }
    }
}

fn notify_window(hwnd: HWND) {
    if !hwnd.0.is_null() {
        unsafe {
            let _ = PostMessageW(hwnd, WM_CAPTURE_ACTION, WPARAM(0), LPARAM(0));
        }
    }
}

fn update_armed(state: &mut CaptureState) {
    let should_arm = state.app_active
        && state.viewer_focused
        && state.remote_showing
        && !state.released
        && state.suspend_count == 0;

    let was_armed = state.router.armed();
    if should_arm == was_armed {
        return;
    }
    state.router.set_armed(should_arm);
    if should_arm {
        state.mods.clear();
        log::write("capture ARMED");
    } else {
        let held = state.router.release_held_keys();
        state.router.forget_swallowed_keys();
        state.mods.clear();
        if !held.is_empty() {
            enqueue_forwards(state, &held);
            notify_window(state.hwnd);
        }
        log::write(&format!(
            "capture disarmed (active={} focused={} remote={} released={} suspend={}) released_keys={}",
            state.app_active,
            state.viewer_focused,
            state.remote_showing,
            state.released,
            state.suspend_count,
            held.len()
        ));
    }
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    let down = match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN => true,
        WM_KEYUP | WM_SYSKEYUP => false,
        _ => return CallNextHookEx(None, code, wparam, lparam),
    };

    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    if (info.flags.0 & LLKHF_INJECTED.0) != 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let vk = info.vkCode;
    let extended = (info.flags.0 & LLKHF_EXTENDED.0) != 0;
    let key = KeyId::new(vk, extended);

    let consume = STATE.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return false;
        };
        let armed = state.router.armed();
        if !armed && !state.router.is_tracking(key) {
            return false;
        }

        state.mods.update(vk, down);
        let mods = state.mods.current();
        let outcome = state.router.route(key, down, mods);

        if should_log(key, down, mods, &mut state.logged_down) {
            let fwds: Vec<String> = outcome
                .forwards
                .iter()
                .map(|f| format!("{}{}", if f.down { "+" } else { "-" }, f.entry.code))
                .collect();
            log::write(&format!(
                "key vk=0x{vk:02x} ext={extended} down={down} armed={armed} consume={} forwards={fwds:?}",
                outcome.consume
            ));
        }

        let mut posted = false;
        if !outcome.forwards.is_empty() {
            enqueue_forwards(&mut state, &outcome.forwards);
            posted = true;
        }
        if outcome.native_paste {
            state.queue.push_back(CaptureAction::NativePaste);
            posted = true;
        }
        if outcome.release {
            log::write("release chord pressed: handing keyboard back to Windows");
            state.released = true;
            state.router.set_armed(false);
            let held = state.router.release_held_keys();
            state.mods.clear();
            enqueue_forwards(&mut state, &held);
            state.queue.push_back(CaptureAction::ReleaseToWindows);
            posted = true;
        }
        if posted {
            notify_window(state.hwnd);
        }
        outcome.consume
    });

    if consume {
        LRESULT(1)
    } else {
        CallNextHookEx(None, code, wparam, lparam)
    }
}

pub fn install(hwnd: HWND) -> bool {
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0) };
    match hook {
        Ok(h) => {
            STATE.with(|cell| {
                let mut state = cell.borrow_mut();
                state.hwnd = hwnd;
                state.hook = h;
            });
            log::write("WH_KEYBOARD_LL hook installed");
            true
        }
        Err(err) => {
            log::write(&format!("WH_KEYBOARD_LL hook install failed: {err}"));
            false
        }
    }
}

pub fn uninstall() {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if !state.hook.is_invalid() {
            let _ = unsafe { UnhookWindowsHookEx(state.hook) };
            state.hook = HHOOK::default();
            log::write("WH_KEYBOARD_LL hook removed");
        }
    });
}

pub fn drain_actions() -> Vec<CaptureAction> {
    STATE.with(|cell| cell.borrow_mut().queue.drain(..).collect())
}

pub fn set_app_active(active: bool) {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.app_active == active {
            return;
        }
        state.app_active = active;
        if active {
            state.released = false;
        }
        update_armed(&mut state);
    });
}

pub fn set_viewer_focused(focused: bool) {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.viewer_focused == focused {
            return;
        }
        state.viewer_focused = focused;
        update_armed(&mut state);
    });
}

pub fn set_remote_showing(showing: bool) {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.remote_showing == showing {
            return;
        }
        state.remote_showing = showing;
        update_armed(&mut state);
    });
}

pub fn begin_suspend(reason: &str) {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.suspend_count += 1;
        log::write(&format!("capture suspend+ ({reason}) count={}", state.suspend_count));
        update_armed(&mut state);
    });
}

pub fn end_suspend(reason: &str) {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.suspend_count = state.suspend_count.saturating_sub(1);
        log::write(&format!("capture suspend- ({reason}) count={}", state.suspend_count));
        update_armed(&mut state);
    });
}

pub fn remote_in_front() -> bool {
    STATE.with(|cell| {
        let state = cell.borrow();
        state.app_active && state.remote_showing
    })
}
