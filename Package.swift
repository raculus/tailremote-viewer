// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "TailRemoteViewer",
    platforms: [.macOS(.v13)],
    targets: [
        .systemLibrary(
            name: "TailRemoteCore",
            path: "core/include"
        ),
        .executableTarget(
            name: "TailRemoteViewer",
            dependencies: ["TailRemoteCore"],
            path: "Sources/TailRemoteViewer",
            linkerSettings: [
                .linkedLibrary("tailremote_core"),
                .linkedFramework("AppKit"),
                .linkedFramework("WebKit"),
                .linkedFramework("ApplicationServices"),
                .linkedFramework("Carbon"),
            ]
        ),
        .testTarget(
            name: "TailRemoteViewerTests",
            dependencies: ["TailRemoteViewer"],
            path: "Tests/KeyRouterTests"
        ),
    ]
)
