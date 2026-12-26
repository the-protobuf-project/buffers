// swift-tools-version:6.0
// A package around the sources of the flatbuffers Swift runtime, whose own
// manifest also pulls in test-only packages from the network.
import PackageDescription

let package = Package(
  name: "RealRuntime",
  platforms: [.macOS(.v13)],
  targets: [
    .target(name: "Common", path: "Sources/Common"),
    .target(name: "FlatBuffers", dependencies: ["Common"], path: "Sources/FlatBuffers"),
    .target(name: "Generated", dependencies: ["FlatBuffers", "Common"], path: "Sources/Generated"),
    .executableTarget(name: "Roundtrip", dependencies: ["FlatBuffers", "Generated"], path: "Sources/Roundtrip"),
  ],
  swiftLanguageModes: [.v6])
