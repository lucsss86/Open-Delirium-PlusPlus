#!/usr/bin/env bash
set -euo pipefail
[[ "$(uname -s)" == Darwin ]] || { echo "Apple SDK builds require macOS and Xcode" >&2; exit 1; }
xcodebuild -version
cd "$(dirname "$0")/../../../.."
root="$PWD"
out="${1:-$root/SDK/bin/apple}"
mkdir -p "$out"; out="$(cd "$out" && pwd)"
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-15.0}"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-12.0}"
for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios aarch64-apple-darwin x86_64-apple-darwin; do
 rustup target add "$target"
 cargo build --locked -p delirium-sdk --features hybrid --release --target "$target" --lib
done
mkdir -p "$out/ios-device" "$out/ios-simulator" "$out/macos"
cp target/aarch64-apple-ios/release/libdelirium_physics.a "$out/ios-device/"
lipo -create target/aarch64-apple-ios-sim/release/libdelirium_physics.a target/x86_64-apple-ios/release/libdelirium_physics.a -output "$out/ios-simulator/libdelirium_physics.a"
lipo -create target/aarch64-apple-darwin/release/libdelirium_physics.dylib target/x86_64-apple-darwin/release/libdelirium_physics.dylib -output "$out/macos/libdelirium_room.dylib"
install_name_tool -id @rpath/libdelirium_room.dylib "$out/macos/libdelirium_room.dylib"
xcodebuild -create-xcframework -library "$out/ios-device/libdelirium_physics.a" -headers crates/delirium-sdk/include -library "$out/ios-simulator/libdelirium_physics.a" -headers crates/delirium-sdk/include -output "$out/DeliriumPhysics.xcframework"
