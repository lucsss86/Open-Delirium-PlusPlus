# Open Delirium++ SDK — 0.9.3 no-game

[Native footing and V22 integration](../docs/NativeFootingStable.md) adds a read-only support predicate, DBM turn stepping and matching Godot bridges. Recovery has no fixed waiting timer.

[BodyTurn integration](../docs/BodyTurn.md): procedural heading control with native balance and optional upper-body turning. The checked-in libraries include BodyTurn and PSAnimateStable.

PSAnimateStable source and its integration guide are now included. [API and balance policies](../docs/PSAnimateStable.md). The checked-in libraries include PSAnimateStable.

`source/` and `build-kit/` now include native hazard/object bracing and render-independent animal controllers. See [implementation and validation](../docs/NATIVE-HAZARD-BRACE-ANIMALS.md) and `source/crates/delirium-sdk/include/open_delirium_behaviours.h` for the added API.

The checked-in `bin/` libraries match the tested BodyTurn SDK from [run 47841744048](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47841744048), source commit `7fe7a58c7a004893077cbf7225744f044e157799`. Hashes are in `SHA256SUMS`; build identity is in `validation/current-build.json`. Earlier milestone reports remain in their named folders. The standalone artifacts include the complete prepared source. To compile locally:

```sh
cargo build --locked --manifest-path SDK/source/Cargo.toml -p delirium-sdk --features hybrid --release
```

Regenerate from the verified upstream 0.9.3 archive with the same preserved Arena data:

```sh
python SDK/build-kit/ports/native093/prepare.py --output build/native093
cargo build --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid
cargo test --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid --test hazard
```

The supplied tuned Morpheme network values and reconstruction boundaries are documented explicitly. Neither game executable is required. Original GTA IV idle inputs, Recovery manifold handoff and balance ownership are retained. Live device gameplay and full Morpheme/RDR2 numerical parity remain unverified.

