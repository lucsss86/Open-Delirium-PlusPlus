# Open Delirium++ SDK — Recovery (0.9.3)

The exact SDK used in Delirium-Recovery.zip, built by [run 47530322848](../../../actions/runs/47530322848) from [commit fe43df7](../../../commit/fe43df7ee434c20c52c64bda2204caaa04ce38b7).

- `source/`: complete prepared Rust workspace (including the upstream source, hybrid overlay, dependencies included in that workspace, licenses and provenance).
- `bin/`: matching Android ARM64, Linux x64 and Windows x64 SDK libraries.
- `validation/`: original native regression reports, provenance and checksums.
- `arena-data/`: inputs packaged by CI.
- `build-kit/`: reproducible preparation code, overlay, data and tests from the exact recovery commit.

The archive workflow verifies all three compiled library hashes against the ones shipped with Recovery before committing the complete source and binaries. Until that workflow finishes, the build-kit is present but the materialized source and binaries may not be present.

Build directly from the archived workspace:
```sh
cargo build --locked --manifest-path SDK/source/Cargo.toml -p delirium-sdk --features hybrid --release
```

Or regenerate from verified upstream v0.9.3:
```sh
python SDK/build-kit/ports/native093/prepare.py --output build/native093
cargo build --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid
```

Instant recovery uses upward-facing physical foot contacts, a same-support-episode latch, and native BodyBalance. Adaptive shielding blends arm requests against balance demand. Original GTA IV idle inputs remain preserved. Compiled tests passed; live device gameplay has not been verified. This is not the Skate or Morpheme SDK.
