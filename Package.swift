// swift-tools-version: 6.0
//
// Phi-Editor is an xtool SwiftPM project: `xtool dev build --ipa` turns the
// `PhiEditor` library product into an unsigned iOS app.
//
// The Rust chart core is linked as a static library. Its search directory is
// taken from `PHI_CORE_LIB_DIR` so the same package builds for:
//   * iOS device   -> Core/lib/ios        (aarch64-apple-ios)
//   * Linux tests  -> Core/lib/linux      (host)
// Run `Scripts/build-core.sh <platform>` to produce either.

import Foundation
import PackageDescription

let coreLibDir = Context.environment["PHI_CORE_LIB_DIR"] ?? "Core/lib/ios"

// The app target imports SwiftUI/UIKit/Metal, which only exist on Apple
// platforms. On Linux only the logic layer and its tests are built.
#if os(Linux)
let includeApp = false
#else
let includeApp = true
#endif

let package = Package(
    name: "PhiEditor",
    platforms: [
        .iOS(.v17),
        .macOS(.v14),
    ],
    products: {
        // xtool expects exactly one library product: the app itself.
        // On Linux only the logic layer is built, so the product is omitted.
        var products: [Product] = []
        if includeApp {
            products.append(.library(name: "PhiEditor", targets: ["PhiEditor"]))
        }
        // XcodeGen builds the app as an Xcode target that depends on the
        // EditorCore *product*, so it has to be exported for that flow.
        // xtool wants exactly one library product, hence the opt-in.
        if Context.environment["PHI_EXPORT_CORE_PRODUCT"] != nil {
            products.append(.library(name: "EditorCore", targets: ["EditorCore"]))
            products.append(.library(name: "COgg", targets: ["COgg"]))
        }
        return products
    }(),
    targets: {
        var targets: [Target] = [
            // C interface to the Rust core (`phi_call` / `phi_free`).
            .systemLibrary(name: "CPhiCore", path: "Core/include"),

            // Ogg Vorbis decoder (stb_vorbis, public domain). AVFoundation
            // does not decode OGG, which most real charts use.
            .target(
                name: "COgg",
                path: "App/COgg",
                publicHeadersPath: "include"
            ),

            // Pure Swift logic: session wrapper, snapshot models, timeline
            // maths, judgement, immersive recording. No UIKit, so it is
            // testable on Linux.
            .target(
                name: "EditorCore",
                dependencies: ["CPhiCore"],
                path: "Editor/EditorCore",
                linkerSettings: [
                    .unsafeFlags(["-L\(coreLibDir)"]),
                ]
            ),

            .testTarget(
                name: "EditorCoreTests",
                dependencies: ["EditorCore"],
                path: "Tests/EditorCoreTests"
            ),
        ]
        if includeApp {
            // The iPadOS app: SwiftUI shell, Metal renderer, audio, editor UI.
            targets.append(.target(
                name: "PhiEditor",
                dependencies: ["EditorCore", "CPhiCore", "COgg"],
                path: "App/PhiEditor"
            ))
        }
        return targets
    }()
)
