import Foundation
import TailRemoteCore

/// Tiny helpers for calling into the shared `tailremote-core` Rust static library.
enum CoreBridge {
    static func takeString(_ ptr: UnsafeMutablePointer<CChar>?) -> String? {
        guard let ptr else { return nil }
        defer { trv_string_free(ptr) }
        return String(cString: ptr)
    }

    static func normalizeURL(_ raw: String) -> URL? {
        raw.withCString { cstr in
            guard let normalized = takeString(trv_normalize_url(cstr)) else { return nil }
            return URL(string: normalized)
        }
    }

    static func isSameOrigin(_ a: URL, _ b: URL) -> Bool {
        a.absoluteString.withCString { ca in
            b.absoluteString.withCString { cb in
                trv_is_same_origin(ca, cb)
            }
        }
    }

    static var focusLoginScript: String {
        takeString(trv_focus_login_script()) ?? ""
    }

    static var blurLoginScript: String {
        takeString(trv_blur_login_script()) ?? ""
    }

    static func localeJSON(code: String) -> String? {
        code.withCString { takeString(trv_locale_json($0)) }
    }
}
