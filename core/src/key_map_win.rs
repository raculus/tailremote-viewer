/// Maps Windows virtual key codes (`VK_*`) plus the `LLKHF_EXTENDED` flag to W3C
/// `KeyboardEvent.code` / `key` values used by the TailRemote web viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEntry {
    pub code: &'static str,
    pub key: &'static str,
    pub shifted_key: Option<&'static str>,
    pub legacy_key_code: u32,
    pub location: u32,
}

impl KeyEntry {
    const fn new(
        code: &'static str,
        key: &'static str,
        shifted_key: Option<&'static str>,
        legacy_key_code: u32,
        location: u32,
    ) -> Self {
        Self {
            code,
            key,
            shifted_key,
            legacy_key_code,
            location,
        }
    }
}

/// Unique key identity combining the Windows virtual-key code and extended flag
/// (e.g. `VK_RETURN` extended=true is `NumpadEnter`, extended=false is `Enter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyId {
    pub vk: u32,
    pub extended: bool,
}

impl KeyId {
    pub const fn new(vk: u32, extended: bool) -> Self {
        Self { vk, extended }
    }
}

/// Look up a W3C key entry for a Windows `WH_KEYBOARD_LL` event.
pub fn lookup(vk: u32, extended: bool) -> Option<KeyEntry> {
    use KeyEntry as E;

    match vk {
        // Letters A-Z (0x41..=0x5A)
        0x41 => Some(E::new("KeyA", "a", Some("A"), 0x41, 0)),
        0x42 => Some(E::new("KeyB", "b", Some("B"), 0x42, 0)),
        0x43 => Some(E::new("KeyC", "c", Some("C"), 0x43, 0)),
        0x44 => Some(E::new("KeyD", "d", Some("D"), 0x44, 0)),
        0x45 => Some(E::new("KeyE", "e", Some("E"), 0x45, 0)),
        0x46 => Some(E::new("KeyF", "f", Some("F"), 0x46, 0)),
        0x47 => Some(E::new("KeyG", "g", Some("G"), 0x47, 0)),
        0x48 => Some(E::new("KeyH", "h", Some("H"), 0x48, 0)),
        0x49 => Some(E::new("KeyI", "i", Some("I"), 0x49, 0)),
        0x4A => Some(E::new("KeyJ", "j", Some("J"), 0x4A, 0)),
        0x4B => Some(E::new("KeyK", "k", Some("K"), 0x4B, 0)),
        0x4C => Some(E::new("KeyL", "l", Some("L"), 0x4C, 0)),
        0x4D => Some(E::new("KeyM", "m", Some("M"), 0x4D, 0)),
        0x4E => Some(E::new("KeyN", "n", Some("N"), 0x4E, 0)),
        0x4F => Some(E::new("KeyO", "o", Some("O"), 0x4F, 0)),
        0x50 => Some(E::new("KeyP", "p", Some("P"), 0x50, 0)),
        0x51 => Some(E::new("KeyQ", "q", Some("Q"), 0x51, 0)),
        0x52 => Some(E::new("KeyR", "r", Some("R"), 0x52, 0)),
        0x53 => Some(E::new("KeyS", "s", Some("S"), 0x53, 0)),
        0x54 => Some(E::new("KeyT", "t", Some("T"), 0x54, 0)),
        0x55 => Some(E::new("KeyU", "u", Some("U"), 0x55, 0)),
        0x56 => Some(E::new("KeyV", "v", Some("V"), 0x56, 0)),
        0x57 => Some(E::new("KeyW", "w", Some("W"), 0x57, 0)),
        0x58 => Some(E::new("KeyX", "x", Some("X"), 0x58, 0)),
        0x59 => Some(E::new("KeyY", "y", Some("Y"), 0x59, 0)),
        0x5A => Some(E::new("KeyZ", "z", Some("Z"), 0x5A, 0)),

        // Digits 0-9 (0x30..=0x39)
        0x30 => Some(E::new("Digit0", "0", Some(")"), 0x30, 0)),
        0x31 => Some(E::new("Digit1", "1", Some("!"), 0x31, 0)),
        0x32 => Some(E::new("Digit2", "2", Some("@"), 0x32, 0)),
        0x33 => Some(E::new("Digit3", "3", Some("#"), 0x33, 0)),
        0x34 => Some(E::new("Digit4", "4", Some("$"), 0x34, 0)),
        0x35 => Some(E::new("Digit5", "5", Some("%"), 0x35, 0)),
        0x36 => Some(E::new("Digit6", "6", Some("^"), 0x36, 0)),
        0x37 => Some(E::new("Digit7", "7", Some("&"), 0x37, 0)),
        0x38 => Some(E::new("Digit8", "8", Some("*"), 0x38, 0)),
        0x39 => Some(E::new("Digit9", "9", Some("("), 0x39, 0)),

        // OEM punctuation (US ANSI layout)
        0xBD => Some(E::new("Minus", "-", Some("_"), 189, 0)),
        0xBB => Some(E::new("Equal", "=", Some("+"), 187, 0)),
        0xDB => Some(E::new("BracketLeft", "[", Some("{"), 219, 0)),
        0xDD => Some(E::new("BracketRight", "]", Some("}"), 221, 0)),
        0xDC => Some(E::new("Backslash", "\\", Some("|"), 220, 0)),
        0xBA => Some(E::new("Semicolon", ";", Some(":"), 186, 0)),
        0xDE => Some(E::new("Quote", "'", Some("\""), 222, 0)),
        0xBC => Some(E::new("Comma", ",", Some("<"), 188, 0)),
        0xBE => Some(E::new("Period", ".", Some(">"), 190, 0)),
        0xBF => Some(E::new("Slash", "/", Some("?"), 191, 0)),
        0xC0 => Some(E::new("Backquote", "`", Some("~"), 192, 0)),
        0xE2 => Some(E::new("IntlBackslash", "\\", Some("|"), 226, 0)),

        // Core keys
        0x0D if extended => Some(E::new("NumpadEnter", "Enter", None, 13, 3)),
        0x0D => Some(E::new("Enter", "Enter", None, 13, 0)),
        0x09 => Some(E::new("Tab", "Tab", None, 9, 0)),
        0x20 => Some(E::new("Space", " ", None, 32, 0)),
        0x08 => Some(E::new("Backspace", "Backspace", None, 8, 0)),
        0x1B => Some(E::new("Escape", "Escape", None, 27, 0)),
        0x5D => Some(E::new("ContextMenu", "ContextMenu", None, 93, 0)),
        0x2C => Some(E::new("PrintScreen", "PrintScreen", None, 44, 0)),
        0x91 => Some(E::new("ScrollLock", "ScrollLock", None, 145, 0)),
        0x13 => Some(E::new("Pause", "Pause", None, 19, 0)),

        // Navigation vs Numpad (when NumLock is off, numpad emits non-extended nav VKs)
        0x2D if extended => Some(E::new("Insert", "Insert", None, 45, 0)),
        0x2D => Some(E::new("Numpad0", "Insert", None, 45, 3)),
        0x2E if extended => Some(E::new("Delete", "Delete", None, 46, 0)),
        0x2E => Some(E::new("NumpadDecimal", "Delete", None, 46, 3)),
        0x24 if extended => Some(E::new("Home", "Home", None, 36, 0)),
        0x24 => Some(E::new("Numpad7", "Home", None, 36, 3)),
        0x23 if extended => Some(E::new("End", "End", None, 35, 0)),
        0x23 => Some(E::new("Numpad1", "End", None, 35, 3)),
        0x21 if extended => Some(E::new("PageUp", "PageUp", None, 33, 0)),
        0x21 => Some(E::new("Numpad9", "PageUp", None, 33, 3)),
        0x22 if extended => Some(E::new("PageDown", "PageDown", None, 34, 0)),
        0x22 => Some(E::new("Numpad3", "PageDown", None, 34, 3)),
        0x25 if extended => Some(E::new("ArrowLeft", "ArrowLeft", None, 37, 0)),
        0x25 => Some(E::new("Numpad4", "ArrowLeft", None, 37, 3)),
        0x27 if extended => Some(E::new("ArrowRight", "ArrowRight", None, 39, 0)),
        0x27 => Some(E::new("Numpad6", "ArrowRight", None, 39, 3)),
        0x26 if extended => Some(E::new("ArrowUp", "ArrowUp", None, 38, 0)),
        0x26 => Some(E::new("Numpad8", "ArrowUp", None, 38, 3)),
        0x28 if extended => Some(E::new("ArrowDown", "ArrowDown", None, 40, 0)),
        0x28 => Some(E::new("Numpad2", "ArrowDown", None, 40, 3)),
        0x0C => Some(E::new("Numpad5", "Clear", None, 12, 3)),

        // Modifiers
        0x5B => Some(E::new("MetaLeft", "Meta", None, 91, 1)),
        0x5C => Some(E::new("MetaRight", "Meta", None, 92, 2)),
        0xA0 => Some(E::new("ShiftLeft", "Shift", None, 16, 1)),
        0xA1 => Some(E::new("ShiftRight", "Shift", None, 16, 2)),
        0xA2 => Some(E::new("ControlLeft", "Control", None, 17, 1)),
        0xA3 => Some(E::new("ControlRight", "Control", None, 17, 2)),
        0xA4 => Some(E::new("AltLeft", "Alt", None, 18, 1)),
        0xA5 => Some(E::new("AltRight", "Alt", None, 18, 2)),
        0x14 => Some(E::new("CapsLock", "CapsLock", None, 20, 0)),
        0x90 => Some(E::new("NumLock", "NumLock", None, 144, 3)),

        // IME / Language keys (Korean Hangul/Hanja)
        0x15 => Some(E::new("Lang1", "HangulMode", None, 21, 0)),
        0x19 => Some(E::new("Lang2", "Hanja", None, 25, 0)),

        // Numpad digits & operators
        0x60 => Some(E::new("Numpad0", "0", None, 96, 3)),
        0x61 => Some(E::new("Numpad1", "1", None, 97, 3)),
        0x62 => Some(E::new("Numpad2", "2", None, 98, 3)),
        0x63 => Some(E::new("Numpad3", "3", None, 99, 3)),
        0x64 => Some(E::new("Numpad4", "4", None, 100, 3)),
        0x65 => Some(E::new("Numpad5", "5", None, 101, 3)),
        0x66 => Some(E::new("Numpad6", "6", None, 102, 3)),
        0x67 => Some(E::new("Numpad7", "7", None, 103, 3)),
        0x68 => Some(E::new("Numpad8", "8", None, 104, 3)),
        0x69 => Some(E::new("Numpad9", "9", None, 105, 3)),
        0x6A => Some(E::new("NumpadMultiply", "*", None, 106, 3)),
        0x6B => Some(E::new("NumpadAdd", "+", None, 107, 3)),
        0x6C => Some(E::new("NumpadComma", ",", None, 108, 3)),
        0x6D => Some(E::new("NumpadSubtract", "-", None, 109, 3)),
        0x6E => Some(E::new("NumpadDecimal", ".", None, 110, 3)),
        0x6F => Some(E::new("NumpadDivide", "/", None, 111, 3)),

        // Function keys F1-F24
        0x70 => Some(E::new("F1", "F1", None, 112, 0)),
        0x71 => Some(E::new("F2", "F2", None, 113, 0)),
        0x72 => Some(E::new("F3", "F3", None, 114, 0)),
        0x73 => Some(E::new("F4", "F4", None, 115, 0)),
        0x74 => Some(E::new("F5", "F5", None, 116, 0)),
        0x75 => Some(E::new("F6", "F6", None, 117, 0)),
        0x76 => Some(E::new("F7", "F7", None, 118, 0)),
        0x77 => Some(E::new("F8", "F8", None, 119, 0)),
        0x78 => Some(E::new("F9", "F9", None, 120, 0)),
        0x79 => Some(E::new("F10", "F10", None, 121, 0)),
        0x7A => Some(E::new("F11", "F11", None, 122, 0)),
        0x7B => Some(E::new("F12", "F12", None, 123, 0)),
        0x7C => Some(E::new("F13", "F13", None, 124, 0)),
        0x7D => Some(E::new("F14", "F14", None, 125, 0)),
        0x7E => Some(E::new("F15", "F15", None, 126, 0)),
        0x7F => Some(E::new("F16", "F16", None, 127, 0)),
        0x80 => Some(E::new("F17", "F17", None, 128, 0)),
        0x81 => Some(E::new("F18", "F18", None, 129, 0)),
        0x82 => Some(E::new("F19", "F19", None, 130, 0)),
        0x83 => Some(E::new("F20", "F20", None, 131, 0)),
        0x84 => Some(E::new("F21", "F21", None, 132, 0)),
        0x85 => Some(E::new("F22", "F22", None, 133, 0)),
        0x86 => Some(E::new("F23", "F23", None, 134, 0)),
        0x87 => Some(E::new("F24", "F24", None, 135, 0)),

        // Media keys
        0xAD => Some(E::new("AudioVolumeMute", "AudioVolumeMute", None, 173, 0)),
        0xAE => Some(E::new("AudioVolumeDown", "AudioVolumeDown", None, 174, 0)),
        0xAF => Some(E::new("AudioVolumeUp", "AudioVolumeUp", None, 175, 0)),
        0xB0 => Some(E::new("MediaTrackNext", "MediaTrackNext", None, 176, 0)),
        0xB1 => Some(E::new("MediaTrackPrevious", "MediaTrackPrevious", None, 177, 0)),
        0xB2 => Some(E::new("MediaStop", "MediaStop", None, 178, 0)),
        0xB3 => Some(E::new("MediaPlayPause", "MediaPlayPause", None, 179, 0)),

        _ => None,
    }
}

pub fn is_media_vk(vk: u32) -> bool {
    matches!(vk, 0xAD..=0xB3)
}

pub fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 0x5B | 0x5C | 0xA0..=0xA5 | 0x14)
}
