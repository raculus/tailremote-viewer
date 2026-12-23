use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const DEFAULT_LANGUAGE: &str = "en";

const BUILTIN_LOCALES: &[(&str, &str)] = &[
    ("en", include_str!("../../locales/en.json")),
    ("ko", include_str!("../../locales/ko.json")),
];

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherStrings {
    pub minimize: String,
    pub close: String,
    pub section_connect: String,
    pub remote_computer: String,
    pub connect: String,
    pub section_devices: String,
    pub empty_devices: String,
    pub logs_folder: String,
    pub enter_host: String,
    pub remove_from_list: String,
    pub language_label: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuStrings {
    pub connection: String,
    pub connect: String,
    pub disconnect: String,
    pub reload: String,
    pub exit: String,
    pub view: String,
    pub refresh_video: String,
    pub full_screen: String,
    pub language: String,
    pub help: String,
    pub about: String,
    pub edit: String,
    pub undo: String,
    pub redo: String,
    pub cut: String,
    pub copy: String,
    pub paste: String,
    pub select_all: String,
    pub window: String,
    pub minimize: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogStrings {
    pub load_error_title: String,
    pub load_error_body_windows: String,
    pub invalid_address: String,
    pub invalid_address_title: String,
    pub process_exited_repeatedly: String,
    pub retry: String,
    pub another_address: String,
    pub close: String,
    pub connect: String,
    pub cancel: String,
    pub ok: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsStrings {
    pub menu_connection: String,
    pub menu_view: String,
    pub menu_language: String,
    pub menu_help: String,
    pub return_chord: String,
    pub webview_init_error_title: String,
    pub webview_init_error_body: String,
    pub connection_error_code: String,
    pub about_text: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacosStrings {
    pub return_chord: String,
    pub system_default_language: String,
    pub permission_title: String,
    pub permission_message: String,
    pub open_system_settings: String,
    pub quit: String,
    pub grant_accessibility: String,
    pub hide_app: String,
    pub quit_app: String,
    pub needs_permission_subtitle: String,
    pub other_app: String,
    pub secure_input_subtitle: String,
    pub connect_dialog_title: String,
    pub connect_dialog_message: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Locale {
    pub code: String,
    pub name: String,
    pub launcher: LauncherStrings,
    pub menu: MenuStrings,
    pub dialog: DialogStrings,
    pub windows: WindowsStrings,
    pub macos: MacosStrings,
}

#[derive(Debug, Clone, Serialize)]
pub struct LanguageOption<'a> {
    pub code: &'a str,
    pub name: &'a str,
}

fn loaded_locales() -> &'static [Locale] {
    static LOCALES: OnceLock<Vec<Locale>> = OnceLock::new();
    LOCALES.get_or_init(|| {
        BUILTIN_LOCALES
            .iter()
            .map(|(code, raw)| {
                serde_json::from_str::<Locale>(raw)
                    .unwrap_or_else(|e| panic!("invalid locale json '{code}': {e}"))
            })
            .collect()
    })
}

pub fn available_languages() -> Vec<LanguageOption<'static>> {
    loaded_locales()
        .iter()
        .map(|l| LanguageOption {
            code: l.code.as_str(),
            name: l.name.as_str(),
        })
        .collect()
}

pub fn normalize_code(code: &str) -> Option<&'static str> {
    let lower = code.trim().to_ascii_lowercase();
    loaded_locales()
        .iter()
        .find(|l| {
            let lc = l.code.to_ascii_lowercase();
            lower == lc
                || lower.starts_with(&format!("{lc}-"))
                || lower.starts_with(&format!("{lc}_"))
        })
        .map(|l| l.code.as_str())
}

#[cfg(target_os = "windows")]
pub fn detect_system() -> &'static str {
    const LANG_KOREAN: u16 = 0x12;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x03FF;
    let detected = match primary {
        LANG_KOREAN => "ko",
        _ => DEFAULT_LANGUAGE,
    };
    normalize_code(detected).unwrap_or(DEFAULT_LANGUAGE)
}

#[cfg(not(target_os = "windows"))]
pub fn detect_system() -> &'static str {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            if let Some(code) = normalize_code(&val) {
                return code;
            }
        }
    }
    DEFAULT_LANGUAGE
}

pub fn locale(code: &str) -> &'static Locale {
    let resolved = normalize_code(code).unwrap_or(DEFAULT_LANGUAGE);
    let locales = loaded_locales();
    locales
        .iter()
        .find(|l| l.code.eq_ignore_ascii_case(resolved))
        .or_else(|| locales.iter().find(|l| l.code == DEFAULT_LANGUAGE))
        .unwrap_or(&locales[0])
}

pub fn format_template(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

impl Locale {
    pub fn menu_connect(&self) -> String {
        format!("{}\tCtrl+Shift+O", self.menu.connect)
    }

    pub fn menu_reload(&self) -> String {
        format!("{}\tCtrl+Shift+R", self.menu.reload)
    }

    pub fn menu_exit(&self) -> String {
        format!("{}\tAlt+F4", self.menu.exit)
    }

    pub fn menu_fullscreen(&self) -> String {
        format!("{}\tF11", self.menu.full_screen)
    }

    pub fn menu_return_chord(&self, chord: &str) -> String {
        format_template(&self.windows.return_chord, &[("chord", chord)])
    }

    pub fn macos_return_chord(&self, chord: &str) -> String {
        format_template(&self.macos.return_chord, &[("chord", chord)])
    }

    pub fn macos_secure_input_subtitle(&self, holder: &str) -> String {
        format_template(&self.macos.secure_input_subtitle, &[("holder", holder)])
    }

    pub fn load_error_body(&self, current_url: &str, message: &str) -> String {
        format_template(
            &self.dialog.load_error_body_windows,
            &[("url", current_url), ("message", message)],
        )
    }

    pub fn invalid_address(&self, raw: &str) -> String {
        format_template(&self.dialog.invalid_address, &[("raw", raw)])
    }

    pub fn webview_init_error_body(&self, err: &str) -> String {
        format_template(&self.windows.webview_init_error_body, &[("err", err)])
    }

    pub fn connection_error_code(&self, code: i32) -> String {
        let code_s = code.to_string();
        format_template(&self.windows.connection_error_code, &[("code", &code_s)])
    }

    pub fn about_text(&self, version: &str, chord: &str, log_path: &str) -> String {
        format_template(
            &self.windows.about_text,
            &[("version", version), ("chord", chord), ("log_path", log_path)],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_locales_parse_and_have_default() {
        let langs = available_languages();
        assert!(langs.iter().any(|l| l.code == DEFAULT_LANGUAGE));
        assert!(langs.iter().any(|l| l.code == "ko"));
    }

    #[test]
    fn normalizes_and_falls_back_to_english() {
        assert_eq!(normalize_code("ko"), Some("ko"));
        assert_eq!(normalize_code("ko-KR"), Some("ko"));
        assert_eq!(normalize_code("en_US"), Some("en"));
        assert_eq!(normalize_code("fr"), None);
        assert_eq!(locale("fr").code, "en");
    }

    #[test]
    fn formats_placeholders() {
        assert_eq!(
            locale("en").invalid_address("bad://"),
            "Could not parse address: bad://"
        );
        assert_eq!(
            locale("ko").connection_error_code(7),
            "연결 오류 코드: 7"
        );
        assert_eq!(
            locale("ko").macos_return_chord("⌃⌥⇧⌘⎋"),
            "Mac으로 돌아가기: ⌃⌥⇧⌘⎋"
        );
    }
}
