import Foundation
import TailRemoteCore

/// Thin Swift wrapper over the shared Rust `MacKeyRouter` (`tailremote-core::key_router::mac`).
/// All key mapping (`KeyMap`) and routing rules live in Rust.
final class KeyRouter {
    struct Flags: OptionSet, Equatable {
        let rawValue: UInt64
        static let capsLock = Flags(rawValue: 0x0001_0000)
        static let shift    = Flags(rawValue: 0x0002_0000)
        static let control  = Flags(rawValue: 0x0004_0000)
        static let option   = Flags(rawValue: 0x0008_0000)
        static let command  = Flags(rawValue: 0x0010_0000)
        static let function = Flags(rawValue: 0x0080_0000)
    }

    enum Event: Equatable {
        case keyDown(keyCode: Int64, isRepeat: Bool)
        case keyUp(keyCode: Int64)
        case flagsChanged(keyCode: Int64)
        case media(nxKey: Int, down: Bool, isRepeat: Bool)
    }

    struct KeyEntry: Equatable, Decodable {
        let code: String
        let key: String
        let shiftedKey: String?
        let legacyKeyCode: UInt32
        let location: UInt32
    }

    struct Forward: Equatable, Decodable {
        let code: String
        let key: String
        let shiftedKey: String?
        let legacyKeyCode: UInt32
        let location: UInt32
        let down: Bool
        let isRepeat: Bool

        var entry: KeyEntry {
            KeyEntry(
                code: code,
                key: key,
                shiftedKey: shiftedKey,
                legacyKeyCode: legacyKeyCode,
                location: location
            )
        }

        private enum CodingKeys: String, CodingKey {
            case code, key
            case shiftedKey = "shifted_key"
            case legacyKeyCode = "legacy_key_code"
            case location, down
            case isRepeat = "is_repeat"
        }
    }

    struct Outcome: Equatable, Decodable {
        let consume: Bool
        let forwards: [Forward]
        let release: Bool
        let nativePaste: Bool

        static let pass = Outcome(consume: false, forwards: [], release: false, nativePaste: false)
        static let swallow = Outcome(consume: true, forwards: [], release: false, nativePaste: false)

        private enum CodingKeys: String, CodingKey {
            case consume, forwards, release
            case nativePaste = "native_paste"
        }
    }

    static var capsLockStandInKeyCode: Int64 {
        trv_mac_router_caps_lock_stand_in_key_code()
    }

    private let handle: OpaquePointer

    var armed: Bool {
        trv_mac_router_armed(handle)
    }

    var capsLockRemapped: Bool = false {
        didSet { trv_mac_router_set_caps_lock_remapped(handle, capsLockRemapped) }
    }

    init() {
        self.handle = trv_mac_router_new()!
    }

    deinit {
        trv_mac_router_free(handle)
    }

    func setArmed(_ value: Bool) {
        trv_mac_router_set_armed(handle, value)
    }

    func forgetSwallowedKeys() {
        trv_mac_router_forget_swallowed(handle)
    }

    func isTracking(_ event: Event) -> Bool {
        let (kind, code, down, isRepeat) = Self.decompose(event)
        return trv_mac_router_is_tracking(handle, kind, code, down, isRepeat)
    }

    func isCapsLockStandIn(_ keyCode: Int64) -> Bool {
        trv_mac_router_is_caps_lock_stand_in(handle, keyCode)
    }

    func route(_ event: Event, flags: Flags) -> Outcome {
        let (kind, code, down, isRepeat) = Self.decompose(event)
        guard let json = CoreBridge.takeString(
            trv_mac_router_route_json(handle, kind, code, down, isRepeat, flags.rawValue)
        ),
              let data = json.data(using: .utf8),
              let outcome = try? JSONDecoder().decode(Outcome.self, from: data) else {
            return .pass
        }
        return outcome
    }

    func releaseHeldKeys() -> [Forward] {
        guard let json = CoreBridge.takeString(trv_mac_router_release_held_keys_json(handle)),
              let data = json.data(using: .utf8),
              let forwards = try? JSONDecoder().decode([Forward].self, from: data) else {
            return []
        }
        return forwards
    }

    static func modifierIsDown(keyCode: Int64, flags: Flags, wasDown: Bool) -> Bool? {
        switch trv_mac_router_modifier_is_down(keyCode, flags.rawValue, wasDown) {
        case 1: return true
        case 0: return false
        default: return nil
        }
    }

    static func forwardJS(_ forward: Forward, flags: Flags) -> String? {
        forward.code.withCString { code in
            forward.key.withCString { key in
                let build: (UnsafePointer<CChar>?) -> String? = { shifted in
                    CoreBridge.takeString(
                        trv_mac_router_forward_js(
                            code,
                            key,
                            shifted,
                            forward.legacyKeyCode,
                            forward.location,
                            forward.down,
                            forward.isRepeat,
                            flags.rawValue
                        )
                    )
                }
                if let shiftedKey = forward.shiftedKey {
                    return shiftedKey.withCString { build($0) }
                }
                return build(nil)
            }
        }
    }

    private static func decompose(_ event: Event) -> (Int32, Int64, Bool, Bool) {
        switch event {
        case let .keyDown(keyCode, isRepeat):
            return (0, keyCode, true, isRepeat)
        case let .keyUp(keyCode):
            return (1, keyCode, false, false)
        case let .flagsChanged(keyCode):
            return (2, keyCode, false, false)
        case let .media(nxKey, down, isRepeat):
            return (3, Int64(nxKey), down, isRepeat)
        }
    }
}
