# Open Delirium++ SDK — 0.9.3 no-game

[Native footing and V22 integration](../docs/NativeFootingStable.md) adds a read-only support predicate, DBM turn stepping and matching Godot bridges. Recovery has no fixed waiting timer.

[BodyTurn integration](../docs/BodyTurn.md): procedural heading control with native balance and optional upper-body turning. The checked-in libraries include BodyTurn and PSAnimateStable.

PSAnimateStable source and its integration guide are now included. [API and balance policies](../docs/PSAnimateStable.md). The checked-in libraries include PSAnimateStable.

The root workspace and the historical `build-kit/` reproduction recipe include native hazard/object bracing and render-independent animal controllers. See [implementation and validation](../docs/NATIVE-HAZARD-BRACE-ANIMALS.md) and `../crates/delirium-sdk/include/open_delirium_behaviours.h` for the added API.

The checked-in `bin/` libraries contain the DeliriumNetwork layered runtime, Phoria's restored weak-brace/solver optimization patches and physical collider editing ABI. Linux x86-64 (AVX2), Android ARM64/ARM32 (API 26) and Windows x86-64 (baseline) were compiled locally using Rust 1.100.1. See `validation/current-build.json` for the tests and limitations. The build-kit overlay is historical; do not use it for this runtime.

```sh
cargo build --locked -p delirium-sdk --features hybrid --release
```

Historical reproducibility only (run from `SDK/build-kit/`): regenerate the archived 0.9.3 overlay. New development belongs in the root workspace, not the overlay:

```sh
python SDK/build-kit/ports/native093/prepare.py --output build/native093
cargo build --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid
cargo test --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid --test hazard
```

The supplied tuned Morpheme network values and reconstruction boundaries are documented explicitly. Neither game executable is required. Original GTA IV idle inputs, Recovery manifold handoff and balance ownership are retained. Live device gameplay and full Morpheme/RDR2 numerical parity remain unverified.

