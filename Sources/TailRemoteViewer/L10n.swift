import Foundation
import TailRemoteCore

struct LocaleOption: Equatable, Decodable {
    let code: String
    let name: String
}

/// Thin wrapper over the shared Rust i18n module (`tailremote-core::i18n`).
enum AppLanguage {
    static let defaultCode = "en"
    static let systemCode = "system"
    private static let defaultsKey = "appLanguage"

    static let available: [LocaleOption] = {
        guard let json = CoreBridge.takeString(trv_available_languages_json()),
              let data = json.data(using: .utf8),
              let options = try? JSONDecoder().decode([LocaleOption].self, from: data) else {
            return [LocaleOption(code: "en", name: "English")]
        }
        return options
    }()

    static var savedLanguage: String? {
        if let saved = UserDefaults.standard.string(forKey: defaultsKey),
           let normalized = normalize(saved) {
            return normalized
        }
        return nil
    }

    static var current: String {
        savedLanguage ?? detectSystem()
    }

    static func set(_ code: String) {
        if code == systemCode {
            UserDefaults.standard.removeObject(forKey: defaultsKey)
            return
        }
        guard let normalized = normalize(code) else { return }
        UserDefaults.standard.set(normalized, forKey: defaultsKey)
    }

    static func normalize(_ raw: String) -> String? {
        raw.withCString { CoreBridge.takeString(trv_normalize_language($0)) }
    }

    static func detectSystem() -> String {
        let preferredLanguages = (UserDefaults.standard.array(forKey: "AppleLanguages") as? [String])
            ?? Locale.preferredLanguages
        if let preferred = preferredLanguages.lazy.compactMap(normalize).first {
            return preferred
        }
        return CoreBridge.takeString(trv_detect_language()) ?? defaultCode
    }

    static func string(_ section: String, _ key: String) -> String {
        current.withCString { code in
            section.withCString { sec in
                key.withCString { k in
                    CoreBridge.takeString(trv_locale_string(code, sec, k)) ?? ""
                }
            }
        }
    }
}

enum L10n {
    private static func s(_ section: String, _ key: String) -> String {
        AppLanguage.string(section, key)
    }

    private static func fmt(_ template: String, _ vars: [String: String]) -> String {
        var out = template
        for (k, v) in vars {
            out = out.replacingOccurrences(of: "{\(k)}", with: v)
        }
        return out
    }

    // Permission gate
    static var permissionTitle: String { s("macos", "permissionTitle") }
    static var permissionMessage: String { s("macos", "permissionMessage") }
    static var openSystemSettings: String { s("macos", "openSystemSettings") }
    static var quit: String { s("macos", "quit") }

    // App menu
    static var aboutApp: String { s("menu", "about") }
    static func returnToMac(_ chord: String) -> String {
        fmt(s("macos", "returnChord"), ["chord": chord])
    }
    static var grantAccessibility: String { s("macos", "grantAccessibility") }
    static var hideApp: String { s("macos", "hideApp") }
    static var quitApp: String { s("macos", "quitApp") }

    // Connection menu
    static var menuConnection: String { s("menu", "connection") }
    static var connectToHostMenu: String { s("menu", "connect") }
    static var disconnectMenu: String { s("menu", "disconnect") }
    static var reload: String { s("menu", "reload") }

    // Edit menu
    static var menuEdit: String { s("menu", "edit") }
    static var undo: String { s("menu", "undo") }
    static var redo: String { s("menu", "redo") }
    static var cut: String { s("menu", "cut") }
    static var copy: String { s("menu", "copy") }
    static var paste: String { s("menu", "paste") }
    static var selectAll: String { s("menu", "selectAll") }

    // View menu
    static var menuView: String { s("menu", "view") }
    static var refreshVideo: String { s("menu", "refreshVideo") }
    static var fullScreen: String { s("menu", "fullScreen") }

    // Language menu
    static var menuLanguage: String { s("menu", "language") }
    static var systemDefaultLanguage: String { s("macos", "systemDefaultLanguage") }

    // Window menu
    static var menuWindow: String { s("menu", "window") }
    static var minimize: String { s("menu", "minimize") }

    // Capture status subtitles
    static var needsPermissionSubtitle: String { s("macos", "needsPermissionSubtitle") }
    static var captureUnavailableSubtitle: String { s("macos", "captureUnavailableSubtitle") }
    static var otherApp: String { s("macos", "otherApp") }
    static func secureInputSubtitle(_ holder: String) -> String {
        fmt(s("macos", "secureInputSubtitle"), ["holder": holder])
    }

    // Connect dialog
    static var connectDialogTitle: String { s("macos", "connectDialogTitle") }
    static var connectDialogMessage: String { s("macos", "connectDialogMessage") }
    static var connectButton: String { s("dialog", "connect") }
    static var cancelButton: String { s("dialog", "cancel") }
    static var okButton: String { s("dialog", "ok") }
    static var invalidAddressTitle: String { s("dialog", "invalidAddressTitle") }
    static func invalidAddress(_ raw: String) -> String {
        fmt(s("dialog", "invalidAddress"), ["raw": raw])
    }

    // Errors
    static var processTerminatedMessage: String { s("dialog", "processExitedRepeatedly") }
    static var loadErrorTitle: String { s("dialog", "loadErrorTitle") }
    static var retryButton: String { s("dialog", "retry") }
    static var anotherAddressButton: String { s("dialog", "anotherAddress") }
    static var closeButton: String { s("dialog", "close") }
}
