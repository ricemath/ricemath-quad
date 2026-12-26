// swift-tools-version: 6.0
import PackageDescription

// Build the C library first (cargo build --release -p ricemath-quad-capi) and pass its folder
// to the linker (-Xlinker -L and -Xlinker -rpath). The manifest has no unsafe flags.
let package = Package(
    name: "RiceMathQuad",
    products: [
        .library(name: "RiceMathQuad", targets: ["RiceMathQuad"]),
        .executable(name: "RiceMathQuadExample", targets: ["RiceMathQuadExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathQuad", path: "Sources/CRiceMathQuad"),
        .target(name: "RiceMathQuad", dependencies: ["CRiceMathQuad"]),
        .executableTarget(name: "RiceMathQuadExample", dependencies: ["RiceMathQuad"]),
        .testTarget(name: "RiceMathQuadTests", dependencies: ["RiceMathQuad"], path: "tests/RiceMathQuadTests"),
    ],
    swiftLanguageModes: [.v6]
)
