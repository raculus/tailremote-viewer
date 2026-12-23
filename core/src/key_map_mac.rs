use super::win::KeyEntry;

impl KeyEntry {
    const fn mac(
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

/// Look up a W3C key entry for a macOS virtual key code (`Carbon kVK_*`).
/// Ported directly from `Sources/TailRemoteViewer/KeyMap.swift`.
pub fn lookup_key(key_code: i64) -> Option<KeyEntry> {
    use KeyEntry as E;

    match key_code {
        // Letters
        0 => Some(E::mac("KeyA", "a", Some("A"), 65, 0)),
        1 => Some(E::mac("KeyS", "s", Some("S"), 83, 0)),
        2 => Some(E::mac("KeyD", "d", Some("D"), 68, 0)),
        3 => Some(E::mac("KeyF", "f", Some("F"), 70, 0)),
        4 => Some(E::mac("KeyH", "h", Some("H"), 72, 0)),
        5 => Some(E::mac("KeyG", "g", Some("G"), 71, 0)),
        6 => Some(E::mac("KeyZ", "z", Some("Z"), 90, 0)),
        7 => Some(E::mac("KeyX", "x", Some("X"), 88, 0)),
        8 => Some(E::mac("KeyC", "c", Some("C"), 67, 0)),
        9 => Some(E::mac("KeyV", "v", Some("V"), 86, 0)),
        11 => Some(E::mac("KeyB", "b", Some("B"), 66, 0)),
        12 => Some(E::mac("KeyQ", "q", Some("Q"), 81, 0)),
        13 => Some(E::mac("KeyW", "w", Some("W"), 87, 0)),
        14 => Some(E::mac("KeyE", "e", Some("E"), 69, 0)),
        15 => Some(E::mac("KeyR", "r", Some("R"), 82, 0)),
        16 => Some(E::mac("KeyY", "y", Some("Y"), 89, 0)),
        17 => Some(E::mac("KeyT", "t", Some("T"), 84, 0)),
        31 => Some(E::mac("KeyO", "o", Some("O"), 79, 0)),
        32 => Some(E::mac("KeyU", "u", Some("U"), 85, 0)),
        34 => Some(E::mac("KeyI", "i", Some("I"), 73, 0)),
        35 => Some(E::mac("KeyP", "p", Some("P"), 80, 0)),
        37 => Some(E::mac("KeyL", "l", Some("L"), 76, 0)),
        38 => Some(E::mac("KeyJ", "j", Some("J"), 74, 0)),
        40 => Some(E::mac("KeyK", "k", Some("K"), 75, 0)),
        45 => Some(E::mac("KeyN", "n", Some("N"), 78, 0)),
        46 => Some(E::mac("KeyM", "m", Some("M"), 77, 0)),

        // Digits
        18 => Some(E::mac("Digit1", "1", Some("!"), 49, 0)),
        19 => Some(E::mac("Digit2", "2", Some("@"), 50, 0)),
        20 => Some(E::mac("Digit3", "3", Some("#"), 51, 0)),
        21 => Some(E::mac("Digit4", "4", Some("$"), 52, 0)),
        23 => Some(E::mac("Digit5", "5", Some("%"), 53, 0)),
        22 => Some(E::mac("Digit6", "6", Some("^"), 54, 0)),
        26 => Some(E::mac("Digit7", "7", Some("&"), 55, 0)),
        28 => Some(E::mac("Digit8", "8", Some("*"), 56, 0)),
        25 => Some(E::mac("Digit9", "9", Some("("), 57, 0)),
        29 => Some(E::mac("Digit0", "0", Some(")"), 48, 0)),

        // Punctuation
        27 => Some(E::mac("Minus", "-", Some("_"), 189, 0)),
        24 => Some(E::mac("Equal", "=", Some("+"), 187, 0)),
        33 => Some(E::mac("BracketLeft", "[", Some("{"), 219, 0)),
        30 => Some(E::mac("BracketRight", "]", Some("}"), 221, 0)),
        42 => Some(E::mac("Backslash", "\\", Some("|"), 220, 0)),
        41 => Some(E::mac("Semicolon", ";", Some(":"), 186, 0)),
        39 => Some(E::mac("Quote", "'", Some("\""), 222, 0)),
        43 => Some(E::mac("Comma", ",", Some("<"), 188, 0)),
        47 => Some(E::mac("Period", ".", Some(">"), 190, 0)),
        44 => Some(E::mac("Slash", "/", Some("?"), 191, 0)),
        50 => Some(E::mac("Backquote", "`", Some("~"), 192, 0)),
        10 => Some(E::mac("IntlBackslash", "§", Some("±"), 0, 0)),
        93 => Some(E::mac("IntlYen", "¥", Some("|"), 0, 0)),
        94 => Some(E::mac("IntlRo", "\\", Some("_"), 0, 0)),

        // Editing / navigation
        36 => Some(E::mac("Enter", "Enter", None, 13, 0)),
        48 => Some(E::mac("Tab", "Tab", None, 9, 0)),
        49 => Some(E::mac("Space", " ", None, 32, 0)),
        51 => Some(E::mac("Backspace", "Backspace", None, 8, 0)),
        53 => Some(E::mac("Escape", "Escape", None, 27, 0)),
        117 => Some(E::mac("Delete", "Delete", None, 46, 0)),
        114 => Some(E::mac("Insert", "Insert", None, 45, 0)),
        115 => Some(E::mac("Home", "Home", None, 36, 0)),
        119 => Some(E::mac("End", "End", None, 35, 0)),
        116 => Some(E::mac("PageUp", "PageUp", None, 33, 0)),
        121 => Some(E::mac("PageDown", "PageDown", None, 34, 0)),
        123 => Some(E::mac("ArrowLeft", "ArrowLeft", None, 37, 0)),
        124 => Some(E::mac("ArrowRight", "ArrowRight", None, 39, 0)),
        125 => Some(E::mac("ArrowDown", "ArrowDown", None, 40, 0)),
        126 => Some(E::mac("ArrowUp", "ArrowUp", None, 38, 0)),
        110 => Some(E::mac("ContextMenu", "ContextMenu", None, 93, 0)),
        102 => Some(E::mac("Lang2", "Eisu", None, 0, 0)),
        104 => Some(E::mac("Lang1", "KanaMode", None, 0, 0)),

        // Modifiers (flagsChanged events)
        55 => Some(E::mac("MetaLeft", "Meta", None, 91, 1)),
        54 => Some(E::mac("MetaRight", "Meta", None, 93, 2)),
        56 => Some(E::mac("ShiftLeft", "Shift", None, 16, 1)),
        60 => Some(E::mac("ShiftRight", "Shift", None, 16, 2)),
        58 => Some(E::mac("AltLeft", "Alt", None, 18, 1)),
        61 => Some(E::mac("AltRight", "Alt", None, 18, 2)),
        59 => Some(E::mac("ControlLeft", "Control", None, 17, 1)),
        62 => Some(E::mac("ControlRight", "Control", None, 17, 2)),
        57 => Some(E::mac("CapsLock", "CapsLock", None, 20, 0)),
        63 => Some(E::mac("Fn", "Fn", None, 0, 0)),

        // Legacy volume key codes
        72 => Some(E::mac("AudioVolumeUp", "AudioVolumeUp", None, 175, 0)),
        73 => Some(E::mac("AudioVolumeDown", "AudioVolumeDown", None, 174, 0)),
        74 => Some(E::mac("AudioVolumeMute", "AudioVolumeMute", None, 173, 0)),

        // Function keys F1-F20
        122 => Some(E::mac("F1", "F1", None, 112, 0)),
        120 => Some(E::mac("F2", "F2", None, 113, 0)),
        99 => Some(E::mac("F3", "F3", None, 114, 0)),
        118 => Some(E::mac("F4", "F4", None, 115, 0)),
        96 => Some(E::mac("F5", "F5", None, 116, 0)),
        97 => Some(E::mac("F6", "F6", None, 117, 0)),
        98 => Some(E::mac("F7", "F7", None, 118, 0)),
        100 => Some(E::mac("F8", "F8", None, 119, 0)),
        101 => Some(E::mac("F9", "F9", None, 120, 0)),
        109 => Some(E::mac("F10", "F10", None, 121, 0)),
        103 => Some(E::mac("F11", "F11", None, 122, 0)),
        111 => Some(E::mac("F12", "F12", None, 123, 0)),
        105 => Some(E::mac("F13", "F13", None, 124, 0)),
        107 => Some(E::mac("F14", "F14", None, 125, 0)),
        113 => Some(E::mac("F15", "F15", None, 126, 0)),
        106 => Some(E::mac("F16", "F16", None, 127, 0)),
        64 => Some(E::mac("F17", "F17", None, 128, 0)),
        79 => Some(E::mac("F18", "F18", None, 129, 0)),
        80 => Some(E::mac("F19", "F19", None, 130, 0)),
        90 => Some(E::mac("F20", "F20", None, 131, 0)),

        // Numpad
        82 => Some(E::mac("Numpad0", "0", None, 96, 3)),
        83 => Some(E::mac("Numpad1", "1", None, 97, 3)),
        84 => Some(E::mac("Numpad2", "2", None, 98, 3)),
        85 => Some(E::mac("Numpad3", "3", None, 99, 3)),
        86 => Some(E::mac("Numpad4", "4", None, 100, 3)),
        87 => Some(E::mac("Numpad5", "5", None, 101, 3)),
        88 => Some(E::mac("Numpad6", "6", None, 102, 3)),
        89 => Some(E::mac("Numpad7", "7", None, 103, 3)),
        91 => Some(E::mac("Numpad8", "8", None, 104, 3)),
        92 => Some(E::mac("Numpad9", "9", None, 105, 3)),
        65 => Some(E::mac("NumpadDecimal", ".", None, 110, 3)),
        67 => Some(E::mac("NumpadMultiply", "*", None, 106, 3)),
        69 => Some(E::mac("NumpadAdd", "+", None, 107, 3)),
        75 => Some(E::mac("NumpadDivide", "/", None, 111, 3)),
        78 => Some(E::mac("NumpadSubtract", "-", None, 109, 3)),
        81 => Some(E::mac("NumpadEqual", "=", None, 187, 3)),
        95 => Some(E::mac("NumpadComma", ",", None, 0, 3)),
        76 => Some(E::mac("NumpadEnter", "Enter", None, 13, 3)),
        71 => Some(E::mac("NumLock", "Clear", None, 12, 3)),

        _ => None,
    }
}

/// Look up an `NX_KEYTYPE_*` media key (aux control button).
pub fn lookup_media(nx_key: i32) -> Option<KeyEntry> {
    use KeyEntry as E;

    match nx_key {
        0 => Some(E::mac("AudioVolumeUp", "AudioVolumeUp", None, 175, 0)),
        1 => Some(E::mac("AudioVolumeDown", "AudioVolumeDown", None, 174, 0)),
        7 => Some(E::mac("AudioVolumeMute", "AudioVolumeMute", None, 173, 0)),
        16 => Some(E::mac("MediaPlayPause", "MediaPlayPause", None, 179, 0)),
        17 | 19 => Some(E::mac("MediaTrackNext", "MediaTrackNext", None, 176, 0)),
        18 | 20 => Some(E::mac("MediaTrackPrevious", "MediaTrackPrevious", None, 177, 0)),
        _ => None,
    }
}
