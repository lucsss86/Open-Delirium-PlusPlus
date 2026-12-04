# Actual Delirium 0.9.3 native SDK, explicit stand-in data

This builds the verified upstream `v0.9.3` engine and SDK. It is not a host
version rename. All Euphoria engine modules in that source are compiled through
the original delirium crate; the provenance inventory records each source hash.
The existing no-game profile is migrated by exact map-record identity: 1,096
records match despite shifted slot numbers; 11 are new. All 613 slots referenced
by the physics core have values. Four new physical constants are explicitly
provisional. The 157 existing unresolved parser-only slots are reported, not
claimed as recovered data. No GTA IV executable or installation is needed.

```
python ports/native093/prepare.py --output /tmp/native093
cargo test --manifest-path /tmp/native093/Cargo.toml -p delirium-data --features provisional --lib
cargo build --manifest-path /tmp/native093/Cargo.toml -p delirium-sdk --features hybrid --release
python ports/native093/test_native.py /tmp/native093/target/release/libdelirium_physics.so
```

The native test executes the actual 21-part ragdoll and balancer for 210 frames,
checks that the character stays upright and responds physically to an impulse.
This is a stand-in-data functional test, not original-game numerical parity.

Godot's existing Android C bridge uses the same original SDK ABI. The built
library is installed as `libdelirium_room.so`; `nm_core_version()` reports 903
and `nm_number_schema()` reports 1107, while the unchanged `nm_version()` is the
upstream ABI version (100). Do not confuse the two version numbers.

Work remaining: original-source protection module integration, native network
ownership across all host controllers, Android device tests and exposure of
playroom-only rendering/model/animal/furniture features to Godot. Compiling the
native Euphoria SDK does not port Bevy's playroom interface into Godot.

No game binary, asset or private extracted parameter profile is committed here.
The root repository's existing public no-game fixture is used for standalone
tests; the Godot host can still supply its private Fred profile and animations.
