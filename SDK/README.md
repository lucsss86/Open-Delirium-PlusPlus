# Open Delirium++ SDK — 0.9.3 no-game

`source/` and `build-kit/` now include native hazard/object bracing and render-independent animal controllers. See [implementation and validation](../docs/NATIVE-HAZARD-BRACE-ANIMALS.md) and `source/crates/delirium-sdk/include/open_delirium_behaviours.h` for the added API.

The checked-in `bin/` libraries, root checksums and original `validation/` reports remain the Recovery archive from [run 47530322848](../../../actions/runs/47530322848), source commit `fe43df7ee434c20c52c64bda2204caaa04ce38b7`. They do **not** contain the new APIs. Download the new `hazard-brace-animals-sdk` and `hazard-brace-animals-windows-sdk` workflow artifacts, or compile the updated source:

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
