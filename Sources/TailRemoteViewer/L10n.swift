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

    static func string(_ section: String, _ key: String, default fallbackText: String = "") -> String {
        current.withCString { code in
            section.withCString { sec in
                key.withCString { k in
                    CoreBridge.takeString(trv_locale_string(code, sec, k)) ?? fallbackText
                }
            }
        }
    }
}

enum L10n {
    private static func s(_ section: String, _ key: String, _ fallback: String) -> String {
        AppLanguage.string(section, key, default: fallback)
    }

    private static func fmt(_ template: String, _ vars: [String: String]) -> String {
        var out = template
        for (k, v) in vars {
            out = out.replacingOccurrences(of: "{\(k)}", with: v)
        }
        return out
    }

    // Permission gate
    static var permissionTitle: String { s("macos", "permissionTitle", "Accessibility Permission Required") }
    static var permissionMessage: String {
        s("macos", "permissionMessage",
          "This app uses Accessibility permission to send every key to the remote computer. It will not connect to a host without this permission.\n\nEnable “TailRemote Viewer” in System Settings → Privacy & Security → Accessibility to continue automatically.")
    }
    static var openSystemSettings: String { s("macos", "openSystemSettings", "Open System Settings") }
    static var quit: String { s("macos", "quit", "Quit") }

    // App menu
    static var aboutApp: String { s("menu", "about", "About TailRemote Viewer") }
    static func returnToMac(_ chord: String) -> String {
        fmt(s("macos", "returnChord", "Return to Mac: {chord}"), ["chord": chord])
    }
    static var grantAccessibility: String { s("macos", "grantAccessibility", "Allow Accessibility…") }
    static var hideApp: String { s("macos", "hideApp", "Hide TailRemote Viewer") }
    static var quitApp: String { s("macos", "quitApp", "Quit TailRemote Viewer") }

    // Connection menu
    static var menuConnection: String { s("menu", "connection", "Connection") }
    static var connectToHostMenu: String { s("menu", "connect", "Connect to Host…") }
    static var disconnectMenu: String { s("menu", "disconnect", "Disconnect") }
    static var reload: String { s("menu", "reload", "Reload") }

    // Edit menu
    static var menuEdit: String { s("menu", "edit", "Edit") }
    static var undo: String { s("menu", "undo", "Undo") }
    static var redo: String { s("menu", "redo", "Redo") }
    static var cut: String { s("menu", "cut", "Cut") }
    static var copy: String { s("menu", "copy", "Copy") }
    static var paste: String { s("menu", "paste", "Paste") }
    static var selectAll: String { s("menu", "selectAll", "Select All") }

    // View menu
    static var menuView: String { s("menu", "view", "View") }
    static var refreshVideo: String { s("menu", "refreshVideo", "Refresh Video") }
    static var fullScreen: String { s("menu", "fullScreen", "Full Screen") }

    // Language menu
    static var menuLanguage: String { s("menu", "language", "Language") }
    static var systemDefaultLanguage: String {
        s("macos", "systemDefaultLanguage", "System Default")
    }

    // Window menu
    static var menuWindow: String { s("menu", "window", "Window") }
    static var minimize: String { s("menu", "minimize", "Minimize") }

    // Capture status subtitles
    static var needsPermissionSubtitle: String {
        s("macos", "needsPermissionSubtitle", "⚠︎ Accessibility permission required — enable it to connect")
    }
    static var captureUnavailableSubtitle: String {
        s("macos", "captureUnavailableSubtitle",
          "⚠︎ Accessibility is enabled, but keyboard capture did not start — quit and reopen the app")
    }
    static var otherApp: String { s("macos", "otherApp", "Another app") }
    static func secureInputSubtitle(_ holder: String) -> String {
        fmt(s("macos", "secureInputSubtitle", "⚠︎ {holder} has Secure Event Input enabled — global shortcuts on this Mac may take precedence"),
            ["holder": holder])
    }

    // Connect dialog
    static var connectDialogTitle: String { s("macos", "connectDialogTitle", "Connect to TailRemote Host") }
    static var connectDialogMessage: String {
        s("macos", "connectDialogMessage", "Enter the host address.\nExample: device.your-tailnet.ts.net (:7443 is used if omitted)")
    }
    static var connectButton: String { s("dialog", "connect", "Connect") }
    static var cancelButton: String { s("dialog", "cancel", "Cancel") }
    static var okButton: String { s("dialog", "ok", "OK") }
    static var invalidAddressTitle: String { s("dialog", "invalidAddressTitle", "Could Not Parse Address") }
    static func invalidAddress(_ raw: String) -> String {
        fmt(s("dialog", "invalidAddress", "Could not parse address: {raw}"), ["raw": raw])
    }

    // Errors
    static var processTerminatedMessage: String {
        s("dialog", "processExitedRepeatedly", "The process displaying the page terminated repeatedly.")
    }
    static var loadErrorTitle: String { s("dialog", "loadErrorTitle", "Could Not Connect to Host") }
    static var retryButton: String { s("dialog", "retry", "Retry") }
    static var anotherAddressButton: String { s("dialog", "anotherAddress", "Another Address…") }
    static var closeButton: String { s("dialog", "close", "Close") }
}
