import Foundation
import TailRemoteCore

/// Thin wrapper over the shared Rust logger (`tailremote-core::log`).
enum Log {
    static let url: URL = {
        let path = CoreBridge.takeString(trv_log_path())
            ?? FileManager.default.homeDirectoryForCurrentUser
                .appendingPathComponent(".tailremoteclient/log.txt").path
        return URL(fileURLWithPath: path)
    }()

    static func start() {
        trv_log_start()
    }

    static func write(_ message: String) {
        message.withCString { trv_log_write($0) }
    }

    static func flush() {
        trv_log_flush()
    }
}
