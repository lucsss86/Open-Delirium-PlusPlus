# Apple SDK port (experimental)
Run build.sh on macOS with full Xcode and an installed Rust toolchain. It targets
iOS ARM64 device and ARM64/x86_64 simulator plus universal macOS. Output is a
static iOS XCFramework and a macOS universal dynamic library. The host still
requires a Godot Apple export template, native extension integration, and an
Apple signing identity/provisioning profile for physical-device distribution.
Not validated on Apple hardware; no IPA or signed application is included.
