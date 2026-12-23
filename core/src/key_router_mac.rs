use std::collections::BTreeSet;

use crate::key_map::mac as mac_map;
use crate::key_map::KeyEntry;

/// CGEventFlags raw bits, including device-dependent left/right modifier bits.
pub mod flags {
    pub const CAPS_LOCK: u64 = 0x0001_0000;
    pub const SHIFT: u64 = 0x0002_0000;
    pub const CONTROL: u64 = 0x0004_0000;
    pub const OPTION: u64 = 0x0008_0000;
    pub const COMMAND: u64 = 0x0010_0000;
    pub const FUNCTION: u64 = 0x0080_0000;

    pub fn is_release_chord(raw: u64) -> bool {
        let mask = COMMAND | CONTROL | OPTION | SHIFT;
        (raw & mask) == mask
    }

    pub fn is_native_paste_chord(raw: u64) -> bool {
        (raw & COMMAND) != 0 && (raw & (CONTROL | OPTION | SHIFT)) == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    KeyDown { key_code: i64, is_repeat: bool },
    KeyUp { key_code: i64 },
    FlagsChanged { key_code: i64 },
    Media { nx_key: i32, down: bool, is_repeat: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forward {
    pub entry: KeyEntry,
    pub down: bool,
    pub is_repeat: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub consume: bool,
    pub forwards: Vec<Forward>,
    pub release: bool,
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

pub const RELEASE_KEY_CODE: i64 = 53; // Escape
pub const CAPS_LOCK_KEY_CODE: i64 = 57;
pub const FN_KEY_CODE: i64 = 63;
/// F20, the key Caps Lock is reported as while CapsLockRemap is on.
pub const CAPS_LOCK_STAND_IN_KEY_CODE: i64 = 90;
pub const V_KEY_CODE: i64 = 9;

/// Pure Rust port of `Sources/TailRemoteViewer/KeyRouter.swift`.
#[derive(Debug, Default)]
pub struct MacKeyRouter {
    armed: bool,
    pub caps_lock_remapped: bool,
    forwarded_down: BTreeSet<i64>,
    swallowed_down: BTreeSet<i64>,
}

impl MacKeyRouter {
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

    pub fn is_tracking(&self, event: Event) -> bool {
        match event {
            Event::KeyDown { key_code, .. }
            | Event::KeyUp { key_code }
            | Event::FlagsChanged { key_code } => {
                self.forwarded_down.contains(&key_code) || self.swallowed_down.contains(&key_code)
            }
            Event::Media { .. } => false,
        }
    }

    pub fn release_held_keys(&mut self) -> Vec<Forward> {
        let held: Vec<i64> = self.forwarded_down.iter().copied().collect();
        self.forwarded_down.clear();
        held.into_iter()
            .filter_map(|kc| {
                mac_map::lookup_key(kc).map(|entry| Forward {
                    entry,
                    down: false,
                    is_repeat: false,
                })
            })
            .collect()
    }

    pub fn is_caps_lock_stand_in(&self, key_code: i64) -> bool {
        self.armed && self.caps_lock_remapped && key_code == CAPS_LOCK_STAND_IN_KEY_CODE
    }

    pub fn route(&mut self, event: Event, raw_flags: u64) -> Outcome {
        match event {
            Event::KeyDown {
                key_code,
                is_repeat,
            } if self.is_caps_lock_stand_in(key_code) => {
                if is_repeat {
                    Outcome::swallow()
                } else {
                    self.caps_lock_press()
                }
            }
            Event::KeyUp { key_code } if self.is_caps_lock_stand_in(key_code) => {
                Outcome::swallow()
            }
            Event::KeyDown {
                key_code,
                is_repeat,
            } => self.key_down(key_code, is_repeat, raw_flags),
            Event::KeyUp { key_code } => self.key_up(key_code),
            Event::FlagsChanged { key_code } => self.flags_changed(key_code, raw_flags),
            Event::Media {
                nx_key,
                down,
                is_repeat,
            } => {
                if !self.armed {
                    return Outcome::pass();
                }
                let Some(entry) = mac_map::lookup_media(nx_key) else {
                    return Outcome::swallow();
                };
                Outcome {
                    consume: true,
                    forwards: vec![Forward {
                        entry,
                        down,
                        is_repeat,
                    }],
                    release: false,
                    native_paste: false,
                }
            }
        }
    }

    fn key_down(&mut self, key_code: i64, is_repeat: bool, raw_flags: u64) -> Outcome {
        if self.forwarded_down.contains(&key_code) {
            if let Some(entry) = mac_map::lookup_key(key_code) {
                return Outcome {
                    consume: true,
                    forwards: vec![Forward {
                        entry,
                        down: true,
                        is_repeat: true,
                    }],
                    release: false,
                    native_paste: false,
                };
            }
            return Outcome::swallow();
        }
        if self.swallowed_down.contains(&key_code) {
            return Outcome::swallow();
        }
        if !self.armed {
            return Outcome::pass();
        }
        if key_code == RELEASE_KEY_CODE && flags::is_release_chord(raw_flags) {
            self.swallowed_down.insert(key_code);
            return Outcome {
                consume: true,
                forwards: Vec::new(),
                release: true,
                native_paste: false,
            };
        }
        let Some(entry) = mac_map::lookup_key(key_code) else {
            self.swallowed_down.insert(key_code);
            return Outcome::swallow();
        };
        self.forwarded_down.insert(key_code);
        Outcome {
            consume: true,
            forwards: vec![Forward {
                entry,
                down: true,
                is_repeat,
            }],
            release: false,
            native_paste: key_code == V_KEY_CODE
                && !is_repeat
                && flags::is_native_paste_chord(raw_flags),
        }
    }

    fn key_up(&mut self, key_code: i64) -> Outcome {
        if self.swallowed_down.remove(&key_code) {
            return Outcome::swallow();
        }
        if self.forwarded_down.remove(&key_code) {
            if let Some(entry) = mac_map::lookup_key(key_code) {
                return Outcome {
                    consume: true,
                    forwards: vec![Forward {
                        entry,
                        down: false,
                        is_repeat: false,
                    }],
                    release: false,
                    native_paste: false,
                };
            }
            return Outcome::swallow();
        }
        Outcome::pass()
    }

    fn flags_changed(&mut self, key_code: i64, raw_flags: u64) -> Outcome {
        if key_code == CAPS_LOCK_KEY_CODE {
            if !self.armed {
                return Outcome::pass();
            }
            return self.caps_lock_press();
        }
        let Some(down) =
            Self::modifier_is_down(key_code, raw_flags, self.forwarded_down.contains(&key_code))
        else {
            return if self.armed {
                Outcome::swallow()
            } else {
                Outcome::pass()
            };
        };
        let Some(entry) = mac_map::lookup_key(key_code) else {
            return if self.armed {
                Outcome::swallow()
            } else {
                Outcome::pass()
            };
        };
        if down {
            if self.forwarded_down.contains(&key_code) {
                return Outcome::swallow();
            }
            if !self.armed {
                return Outcome::pass();
            }
            self.forwarded_down.insert(key_code);
            Outcome {
                consume: true,
                forwards: vec![Forward {
                    entry,
                    down: true,
                    is_repeat: false,
                }],
                release: false,
                native_paste: false,
            }
        } else if self.forwarded_down.remove(&key_code) {
            Outcome {
                consume: true,
                forwards: vec![Forward {
                    entry,
                    down: false,
                    is_repeat: false,
                }],
                release: false,
                native_paste: false,
            }
        } else {
            Outcome::pass()
        }
    }

    fn caps_lock_press(&self) -> Outcome {
        let Some(entry) = mac_map::lookup_key(CAPS_LOCK_KEY_CODE) else {
            return Outcome::swallow();
        };
        Outcome {
            consume: true,
            forwards: vec![
                Forward {
                    entry,
                    down: true,
                    is_repeat: false,
                },
                Forward {
                    entry,
                    down: false,
                    is_repeat: false,
                },
            ],
            release: false,
            native_paste: false,
        }
    }

    /// NX_DEVICE*KEYMASK left/right bits (IOLLEvent.h).
    pub fn modifier_is_down(key_code: i64, raw_flags: u64, was_down: bool) -> Option<bool> {
        if key_code == FN_KEY_CODE {
            return Some((raw_flags & flags::FUNCTION) != 0);
        }
        let (group, own, pair) = match key_code {
            55 => (flags::COMMAND, 0x0008, 0x0018), // MetaLeft
            54 => (flags::COMMAND, 0x0010, 0x0018), // MetaRight
            56 => (flags::SHIFT, 0x0002, 0x0006),   // ShiftLeft
            60 => (flags::SHIFT, 0x0004, 0x0006),   // ShiftRight
            58 => (flags::OPTION, 0x0020, 0x0060),  // AltLeft
            61 => (flags::OPTION, 0x0040, 0x0060),  // AltRight
            59 => (flags::CONTROL, 0x0001, 0x2001), // ControlLeft
            62 => (flags::CONTROL, 0x2000, 0x2001), // ControlRight
            _ => return None,
        };
        if (raw_flags & group) == 0 {
            return Some(false);
        }
        if (raw_flags & own) != 0 {
            return Some(true);
        }
        if (raw_flags & pair) != 0 {
            return Some(false);
        }
        Some(!was_down)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn armed() -> MacKeyRouter {
        let mut r = MacKeyRouter::new();
        r.set_armed(true);
        r
    }

    #[test]
    fn mac_release_chord_triggers_release() {
        let mut r = armed();
        let all = flags::COMMAND | flags::CONTROL | flags::OPTION | flags::SHIFT;
        let out = r.route(
            Event::KeyDown {
                key_code: RELEASE_KEY_CODE,
                is_repeat: false,
            },
            all,
        );
        assert!(out.consume && out.release && out.forwards.is_empty());
        let up = r.route(
            Event::KeyUp {
                key_code: RELEASE_KEY_CODE,
            },
            all,
        );
        assert_eq!(up, Outcome::swallow());
    }

    #[test]
    fn mac_caps_lock_stand_in_emits_press_and_release() {
        let mut r = armed();
        r.caps_lock_remapped = true;
        let out = r.route(
            Event::KeyDown {
                key_code: CAPS_LOCK_STAND_IN_KEY_CODE,
                is_repeat: false,
            },
            0,
        );
        assert!(out.consume);
        assert_eq!(out.forwards.len(), 2);
        assert_eq!(out.forwards[0].entry.code, "CapsLock");
        assert!(out.forwards[0].down);
        assert!(!out.forwards[1].down);
    }

    #[test]
    fn mac_native_paste_for_cmd_v_only() {
        let mut r = armed();
        let out = r.route(
            Event::KeyDown {
                key_code: V_KEY_CODE,
                is_repeat: false,
            },
            flags::COMMAND,
        );
        assert!(out.native_paste);
        let _ = r.route(Event::KeyUp { key_code: V_KEY_CODE }, flags::COMMAND);

        let out2 = r.route(
            Event::KeyDown {
                key_code: V_KEY_CODE,
                is_repeat: false,
            },
            flags::COMMAND | flags::SHIFT,
        );
        assert!(!out2.native_paste);
    }

    #[test]
    fn mac_media_keys_forward_and_unknown_swallow() {
        let mut r = armed();
        let vol_up = r.route(
            Event::Media {
                nx_key: 0,
                down: true,
                is_repeat: false,
            },
            0,
        );
        assert!(vol_up.consume);
        assert_eq!(vol_up.forwards[0].entry.code, "AudioVolumeUp");

        let bright = r.route(
            Event::Media {
                nx_key: 2,
                down: true,
                is_repeat: false,
            },
            0,
        );
        assert_eq!(bright, Outcome::swallow());
    }

    #[test]
    fn mac_modifier_side_bits_distinguish_left_and_right() {
        assert_eq!(
            MacKeyRouter::modifier_is_down(55, flags::COMMAND | 0x0008, false),
            Some(true)
        );
        assert_eq!(
            MacKeyRouter::modifier_is_down(54, flags::COMMAND | 0x0008, false),
            Some(false)
        );
        assert_eq!(
            MacKeyRouter::modifier_is_down(55, flags::COMMAND, false),
            Some(true)
        );
        assert_eq!(
            MacKeyRouter::modifier_is_down(55, flags::COMMAND, true),
            Some(false)
        );
    }
}
