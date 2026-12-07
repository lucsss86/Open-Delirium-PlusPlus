# Open Delirium++ SDK — 0.9.3 no-game

[BodyTurn integration](../docs/BodyTurn.md): procedural heading control with native balance and optional upper-body turning. BodyTurn's new APIs require the BodyTurn build; the previous published binary identity remains recorded until that build is promoted.

PSAnimateStable source and its integration guide are now included. [API and balance policies](../docs/PSAnimateStable.md). The checked-in libraries include PSAnimateStable.

`source/` and `build-kit/` now include native hazard/object bracing and render-independent animal controllers. See [implementation and validation](../docs/NATIVE-HAZARD-BRACE-ANIMALS.md) and `source/crates/delirium-sdk/include/open_delirium_behaviours.h` for the added API.

The checked-in `bin/` libraries match the tested PSAnimateStable SDK from [run 47721575943](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47721575943), source commit `fb2f8771c2499de9ff9b375f81d03943c96b1484`. Hashes are in `SHA256SUMS`; build identity is in `validation/current-build.json`. Earlier milestone reports remain in their named folders. The standalone artifacts include the complete prepared source. To compile locally:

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
