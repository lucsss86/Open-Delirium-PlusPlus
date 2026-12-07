# Open Delirium++ SDK — 0.9.3 no-game

PSAnimateStable source and its integration guide are now included. [API and balance policies](../docs/PSAnimateStable.md). The new APIs require the PSAnimateStable build; the previous published binary identity remains recorded until that build is promoted.

`source/` and `build-kit/` now include native hazard/object bracing and render-independent animal controllers. See [implementation and validation](../docs/NATIVE-HAZARD-BRACE-ANIMALS.md) and `source/crates/delirium-sdk/include/open_delirium_behaviours.h` for the added API.

The checked-in `bin/` libraries now match the tested native hazard/bracing/animal SDK from [run 47686313508](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47686313508), source commit `f59a88f9224cfd78a01886e7d46db17f59009b41`. Platform hashes are in `SHA256SUMS`; `validation/current-build.json` records the build identity. Original Recovery reports are retained in `validation/recovery/`. The complete new source and standalone artifacts are also available from that run. To compile locally:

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
