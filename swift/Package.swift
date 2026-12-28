// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathNbody",
    products: [
        .library(name: "RiceMathNbody", targets: ["RiceMathNbody"]),
        .executable(name: "RiceMathNbodyExample", targets: ["RiceMathNbodyExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathNbody", path: "Sources/CRiceMathNbody"),
        .target(name: "RiceMathNbody", dependencies: ["CRiceMathNbody"]),
        .executableTarget(name: "RiceMathNbodyExample", dependencies: ["RiceMathNbody"]),
        .testTarget(
            name: "RiceMathNbodyTests",
            dependencies: ["RiceMathNbody", "CRiceMathNbody"],
            path: "tests/RiceMathNbodyTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
