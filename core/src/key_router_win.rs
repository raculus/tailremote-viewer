use std::collections::BTreeSet;

use crate::key_map::{self, KeyEntry, KeyId};

/// Modifier state tracked across `WH_KEYBOARD_LL` events.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub caps: bool,
}

impl Modifiers {
    /// Release chord on Windows: `Ctrl+Alt+Shift+Esc`.
    pub fn is_release_chord(self) -> bool {
        self.ctrl && self.alt && self.shift
    }

    /// The chord the viewer treats as a native paste: `Ctrl+V` or `Meta+V`.
    pub fn is_native_paste_chord(self) -> bool {
        (self.ctrl && !self.alt && !self.shift && !self.meta)
            || (self.meta && !self.ctrl && !self.alt && !self.shift)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forward {
    pub entry: KeyEntry,
    pub down: bool,
    pub is_repeat: bool,
    pub modifiers: Modifiers,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub consume: bool,
    pub forwards: Vec<Forward>,
    /// The release chord was pressed: hand the keyboard back to Windows.
    pub release: bool,
    /// Ctrl+V / Win+V was forwarded: trigger a native paste in the page.
    pub native_paste: bool,
}

impl Outcome {
    pub const fn pass() -> Self {
        Self {
            consume: false,
            forwards: Vec::new(),
            release: false,
            native_paste: false,
        }
    }

    pub const fn swallow() -> Self {
        Self {
            consume: true,
            forwards: Vec::new(),
            release: false,
            native_paste: false,
        }
    }
}

const VK_ESCAPE: u32 = 0x1B;
const VK_V: u32 = 0x56;

/// Decides, for every keyboard event, whether Windows may see it or whether it goes to the
/// host. Pure Rust (no Win32 dependency) so the rules are unit-tested on any platform.
///
/// Rule: while `armed`, nothing reaches Windows. Every key, modifier, Caps Lock, and media
/// key is consumed; keys the host understands are forwarded, the rest are dropped. The one
/// exception is the release chord `Ctrl+Alt+Shift+Esc`, which hands the keyboard back.
#[derive(Debug, Default)]
pub struct KeyRouter {
    armed: bool,
    /// Keys whose press was forwarded: repeats and release follow, even after disarming.
    forwarded_down: BTreeSet<KeyId>,
    /// Keys whose press was eaten without forwarding: their repeats and release are eaten too.
    swallowed_down: BTreeSet<KeyId>,
}

impl KeyRouter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn armed(&self) -> bool {
        self.armed
    }

    pub fn set_armed(&mut self, value: bool) {
        self.armed = value;
    }

    pub fn forget_swallowed_keys(&mut self) {
        self.swallowed_down.clear();
    }

    pub fn is_tracking(&self, key: KeyId) -> bool {
        self.forwarded_down.contains(&key) || self.swallowed_down.contains(&key)
    }

    #[cfg(test)]
    pub fn forwarded_down_count(&self) -> usize {
        self.forwarded_down.len()
    }

    /// Releases every key still held on the host (used when handing the keyboard back).
    pub fn release_held_keys(&mut self) -> Vec<Forward> {
        let held: Vec<KeyId> = self.forwarded_down.iter().copied().collect();
        self.forwarded_down.clear();
        let mods = Modifiers::default();
        held.into_iter()
            .filter_map(|id| {
                key_map::lookup(id.vk, id.extended).map(|entry| Forward {
                    entry,
                    down: false,
                    is_repeat: false,
                    modifiers: mods,
                })
            })
            .collect()
    }

    pub fn route(&mut self, key: KeyId, down: bool, modifiers: Modifiers) -> Outcome {
        if down {
            self.key_down(key, modifiers)
        } else {
            self.key_up(key, modifiers)
        }
    }

    fn key_down(&mut self, key: KeyId, modifiers: Modifiers) -> Outcome {
        if self.forwarded_down.contains(&key) {
            if let Some(entry) = key_map::lookup(key.vk, key.extended) {
                return Outcome {
                    consume: true,
                    forwards: vec![Forward {
                        entry,
                        down: true,
                        is_repeat: true,
                        modifiers,
                    }],
                    release: false,
                    native_paste: false,
                };
            }
            return Outcome::swallow();
        }
        if self.swallowed_down.contains(&key) {
            return Outcome::swallow();
        }
        if !self.armed {
            return Outcome::pass();
        }

        if key.vk == VK_ESCAPE && modifiers.is_release_chord() {
            self.swallowed_down.insert(key);
            return Outcome {
                consume: true,
                forwards: Vec::new(),
                release: true,
                native_paste: false,
            };
        }

        let Some(entry) = key_map::lookup(key.vk, key.extended) else {
            // Keys the host has no code for are still kept away from Windows.
            self.swallowed_down.insert(key);
            return Outcome::swallow();
        };

        self.forwarded_down.insert(key);
        let native_paste = key.vk == VK_V && modifiers.is_native_paste_chord();
        Outcome {
            consume: true,
            forwards: vec![Forward {
                entry,
                down: true,
                is_repeat: false,
                modifiers,
            }],
            release: false,
            native_paste,
        }
    }

    fn key_up(&mut self, key: KeyId, modifiers: Modifiers) -> Outcome {
        if self.swallowed_down.remove(&key) {
            return Outcome::swallow();
        }
        if self.forwarded_down.remove(&key) {
            if let Some(entry) = key_map::lookup(key.vk, key.extended) {
                return Outcome {
                    consume: true,
                    forwards: vec![Forward {
                        entry,
                        down: false,
                        is_repeat: false,
                        modifiers,
                    }],
                    release: false,
                    native_paste: false,
                };
            }
            return Outcome::swallow();
        }
        // A key pressed before arming: Windows saw its press, so let it see the release.
        Outcome::pass()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_A: KeyId = KeyId::new(0x41, false);
    const KEY_V: KeyId = KeyId::new(0x56, false);
    const TAB: KeyId = KeyId::new(0x09, false);
    const ESC: KeyId = KeyId::new(0x1B, false);
    const LALT: KeyId = KeyId::new(0xA4, false);
    const LCTRL: KeyId = KeyId::new(0xA2, false);
    const LWIN: KeyId = KeyId::new(0x5B, true);
    const RETURN: KeyId = KeyId::new(0x0D, false);
    const NUMPAD_ENTER: KeyId = KeyId::new(0x0D, true);
    const UNKNOWN: KeyId = KeyId::new(0xFE, false);

    fn armed() -> KeyRouter {
        let mut r = KeyRouter::new();
        r.set_armed(true);
        r
    }

    fn codes(o: &Outcome) -> Vec<String> {
        o.forwards
            .iter()
            .map(|f| format!("{}{}", if f.down { "+" } else { "-" }, f.entry.code))
            .collect()
    }

    #[test]
    fn unarmed_passes_everything() {
        let mut r = KeyRouter::new();
        assert_eq!(r.route(KEY_A, true, Modifiers::default()), Outcome::pass());
        assert_eq!(r.route(KEY_A, false, Modifiers::default()), Outcome::pass());
        assert_eq!(r.route(LWIN, true, Modifiers::default()), Outcome::pass());
    }

    #[test]
    fn armed_forwards_press_repeat_and_release() {
        let mut r = armed();
        let down = r.route(KEY_A, true, Modifiers::default());
        assert!(down.consume);
        assert_eq!(codes(&down), vec!["+KeyA"]);
        assert!(!down.forwards[0].is_repeat);

        let repeat = r.route(KEY_A, true, Modifiers::default());
        assert_eq!(codes(&repeat), vec!["+KeyA"]);
        assert!(repeat.forwards[0].is_repeat);

        let up = r.route(KEY_A, false, Modifiers::default());
        assert!(up.consume);
        assert_eq!(codes(&up), vec!["-KeyA"]);
    }

    #[test]
    fn alt_tab_goes_to_host_even_when_alt_released_first() {
        let mut r = armed();
        let alt_mods = Modifiers {
            alt: true,
            ..Default::default()
        };
        assert_eq!(codes(&r.route(LALT, true, alt_mods)), vec!["+AltLeft"]);
        assert_eq!(codes(&r.route(TAB, true, alt_mods)), vec!["+Tab"]);
        assert_eq!(
            codes(&r.route(LALT, false, Modifiers::default())),
            vec!["-AltLeft"]
        );
        let up = r.route(TAB, false, Modifiers::default());
        assert!(up.consume);
        assert_eq!(codes(&up), vec!["-Tab"]);
        assert_eq!(r.forwarded_down_count(), 0);
    }

    #[test]
    fn distinguishes_enter_and_numpad_enter() {
        let mut r = armed();
        assert_eq!(
            codes(&r.route(RETURN, true, Modifiers::default())),
            vec!["+Enter"]
        );
        assert_eq!(
            codes(&r.route(NUMPAD_ENTER, true, Modifiers::default())),
            vec!["+NumpadEnter"]
        );
    }

    #[test]
    fn release_follows_key_pressed_while_armed() {
        let mut r = armed();
        let _ = r.route(KEY_A, true, Modifiers::default());
        r.set_armed(false);
        let up = r.route(KEY_A, false, Modifiers::default());
        assert!(up.consume);
        assert_eq!(codes(&up), vec!["-KeyA"]);
    }

    #[test]
    fn release_of_key_pressed_before_arming_passes() {
        let mut r = armed();
        assert_eq!(r.route(KEY_A, false, Modifiers::default()), Outcome::pass());
    }

    #[test]
    fn unknown_keys_are_swallowed_while_armed() {
        let mut r = armed();
        assert_eq!(r.route(UNKNOWN, true, Modifiers::default()), Outcome::swallow());
        assert_eq!(r.route(UNKNOWN, true, Modifiers::default()), Outcome::swallow());
        assert_eq!(r.route(UNKNOWN, false, Modifiers::default()), Outcome::swallow());
    }

    #[test]
    fn release_chord_hands_keyboard_back() {
        let mut r = armed();
        let all = Modifiers {
            ctrl: true,
            alt: true,
            shift: true,
            ..Default::default()
        };
        let down = r.route(ESC, true, all);
        assert!(down.consume);
        assert!(down.release);
        assert!(down.forwards.is_empty());
        assert_eq!(r.route(ESC, false, all), Outcome::swallow());

        let two = Modifiers {
            ctrl: true,
            alt: true,
            ..Default::default()
        };
        let normal = r.route(ESC, true, two);
        assert!(!normal.release);
        assert_eq!(codes(&normal), vec!["+Escape"]);
    }

    #[test]
    fn native_paste_triggered_for_ctrl_v_and_meta_v() {
        let mut r = armed();
        let ctrl_only = Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let o1 = r.route(KEY_V, true, ctrl_only);
        assert!(o1.native_paste);
        let o1_rep = r.route(KEY_V, true, ctrl_only);
        assert!(!o1_rep.native_paste);
        let _ = r.route(KEY_V, false, ctrl_only);

        let meta_only = Modifiers {
            meta: true,
            ..Default::default()
        };
        let o2 = r.route(KEY_V, true, meta_only);
        assert!(o2.native_paste);
        let _ = r.route(KEY_V, false, meta_only);

        let ctrl_shift = Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        };
        let o3 = r.route(KEY_V, true, ctrl_shift);
        assert!(!o3.native_paste);
    }

    #[test]
    fn release_held_keys_clears_state() {
        let mut r = armed();
        let mods = Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let _ = r.route(LCTRL, true, mods);
        let _ = r.route(KEY_A, true, mods);
        let released = r.release_held_keys();
        let released_codes: BTreeSet<_> = released.iter().map(|f| f.entry.code).collect();
        assert!(released_codes.contains("ControlLeft"));
        assert!(released_codes.contains("KeyA"));
        assert_eq!(r.forwarded_down_count(), 0);
        assert!(r.release_held_keys().is_empty());
    }
}
