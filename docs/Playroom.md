# Open Delirium++ Playroom (native Rust / Bevy)

This is upstream Delirium 0.9.3's actual Playroom with our current native engine and standalone hybrid profile, not the Godot sandbox or a replacement renderer.

## Running
Extract the platform ZIP and run `delirium-room.exe` (Windows) or `./delirium-room` (Linux; use `chmod +x delirium-room` if the archive extractor loses the execute bit). Use `--safe` for lower graphics settings. Linux requires desktop graphics/audio runtime libraries and a compatible GPU/driver. The inherited x86-64-v3 target assumes AVX2/FMA support. Neither GTA IV nor any game executable is needed for the standalone Playroom. Game-backed extras remain optional and require the corresponding user-owned game files.

## What is changed
- Original Bevy Playroom interface, stages, props, native physics and reaction controls.
- Default standalone profile and 21-part character loaded from the same SDK character JSON.
- Standalone authored fallback weapons, materials and get-up/idle/locomotion clips adapted from ronokopl's no-game port. They are not GTA IV animations or original-game tuning.
- Reactions page: native hazard awareness, instant physical support recovery and optional BodyTurn.
- The main actor uses the same shared SDK network, with original native task ownership respected. Room toys are sensed via approximate boxes; actual toy collision remains the original Rapier-to-native impulse integration.
- Core PSAnimateStable and other SDK APIs are compiled into the engine; a separate Playroom animation-editor integration for those APIs is not yet provided.

The original Playroom renderer and procedural body presentation are retained, with a blue default palette in standalone mode. This is not a port of the custom Godot Fred mesh. Some inherited game-backed features and full original-game parity are not available without their respective assets. The no-game tuning profile is provisional and not all optional data are resolved.

## Build from source
```sh
cargo build --locked --release -p delirium-room
cargo run --locked --release -p delirium-room -- --safe
python tools/playroom/validate.py target/release/delirium-room
```

The release workflow builds Windows and Linux and verifies native headless startup with no game files, 21 finite body transforms and physical movement in room and stairs scenarios. This does not certify interactive GPU rendering or all gameplay features. Check the workflow run for actual status.

Credits: PVCPC's Delirium Physics (0.9.3), ronokopl's no-game branch, and Open Delirium++ contributions. See root LICENSE and CREDITS.md. Independent GPL-3.0-only project; no affiliation with NaturalMotion, Rockstar or Take-Two.
