// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathMie",
    products: [
        .library(name: "RiceMathMie", targets: ["RiceMathMie"]),
        .executable(name: "RiceMathMieExample", targets: ["RiceMathMieExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathMie", path: "Sources/CRiceMathMie"),
        .target(name: "RiceMathMie", dependencies: ["CRiceMathMie"]),
        .executableTarget(name: "RiceMathMieExample", dependencies: ["RiceMathMie"]),
        .testTarget(
            name: "RiceMathMieTests",
            dependencies: ["RiceMathMie"],
            path: "tests/RiceMathMieTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
