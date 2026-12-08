# V22 sandbox integration

This folder contains the updated bridge, changed gameplay scripts, tests and compiled native libraries for the supplied Delirium-V22-Graphics-Fred.zip. The original V22 asset archive remains separate; this repository folder alone is not the full Godot game distribution.

Apply the compact V23 update to a copy of V22 with Godot closed, then reopen project.godot. Matching Android ARM64, Linux x86-64 and Windows x86-64 SDK/bridge pairs are included in bin. Preserve the other V22 binaries and assets. No GTA IV installation is required.

The SDK source is the root Rust workspace (../crates), with the reproducible 0.9.3 build recipe under ../SDK/build-kit. Native support recovery, footing, turning, hazard perception and animation arbitration are SDK policy; Godot supplies input, task handoff and visual presentation.

See README-NATIVE-BODYTURN-STABLE.md and ../docs/FootingStableChecklist.md for validated behaviour and remaining limits. The CI build is https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47867786667 .
