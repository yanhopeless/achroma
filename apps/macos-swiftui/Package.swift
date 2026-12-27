// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "AchromaMac",
    platforms: [
        .macOS(.v14)
    ],
    products: [
        .executable(name: "Achroma", targets: ["AchromaMac"])
    ],
    targets: [
        .target(
            name: "CAchromaFFI",
            path: "Sources/CAchromaFFI",
            publicHeadersPath: "include"
        ),
        .executableTarget(
            name: "AchromaMac",
            dependencies: ["CAchromaFFI"],
            path: "Sources/AchromaMac",
            linkerSettings: [
                .linkedFramework("AppKit"),
                .linkedFramework("SwiftUI"),
                .linkedFramework("CoreGraphics"),
                .linkedFramework("Security"),
                .linkedFramework("IOKit")
            ]
        )
    ]
)
