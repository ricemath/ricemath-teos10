// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathTeos10",
    products: [
        .library(name: "RiceMathTeos10", targets: ["RiceMathTeos10"]),
        .executable(name: "RiceMathTeos10Example", targets: ["RiceMathTeos10Example"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathTeos10", path: "Sources/CRiceMathTeos10"),
        .target(name: "RiceMathTeos10", dependencies: ["CRiceMathTeos10"]),
        .executableTarget(name: "RiceMathTeos10Example", dependencies: ["RiceMathTeos10"]),
        .testTarget(
            name: "RiceMathTeos10Tests",
            dependencies: ["RiceMathTeos10"],
            path: "tests/RiceMathTeos10Tests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
