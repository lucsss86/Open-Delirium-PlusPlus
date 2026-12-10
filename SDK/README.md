# Open Delirium++ SDK — 0.9.3 no-game

[Native footing and V22 integration](../docs/NativeFootingStable.md) adds a read-only support predicate, DBM turn stepping and matching Godot bridges. Recovery has no fixed waiting timer.

[BodyTurn integration](../docs/BodyTurn.md): procedural heading control with native balance and optional upper-body turning. The checked-in libraries include BodyTurn and PSAnimateStable.

PSAnimateStable source and its integration guide are now included. [API and balance policies](../docs/PSAnimateStable.md). The checked-in libraries include PSAnimateStable.

The root workspace and the historical `build-kit/` reproduction recipe include native hazard/object bracing and render-independent animal controllers. See [implementation and validation](../docs/NATIVE-HAZARD-BRACE-ANIMALS.md) and `../crates/delirium-sdk/include/open_delirium_behaviours.h` for the added API.

The checked-in `bin/` libraries match the finite-mass obstacle and shared animal/cut capsule SDK from [run 48616784395](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/48616784395), source commit `946bc62de4caf18d3e1c70b4140bba4206300358`. All platform builds and the existing regression suite passed. New integration and device runtime validation are separate.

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

