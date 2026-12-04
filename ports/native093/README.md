# Open Delirium++ 0.9.3 native build

This is the sole current build path, now on main. It prepares the SHA-verified
upstream 0.9.3 source and applies the existing native overlay. The old 0.7.0
working tree/build is removed. Compatibility map data is retained only to migrate
the supplied 1,096-slot input profile into the 1,107-slot native table.

Default inputs are in `data/arena`: the exact expanded Arena profile, current
21-part hybrid character/idle reference and retargeted idle entry. The engine
and behaviour algorithms are unchanged by this input refresh. Full source and
provenance accompany the GitHub SDK artifact; no game executable is required.

```sh
python ports/native093/prepare.py --output build/native093
cargo build --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid
python ports/native093/test_native.py build/native093/target/debug/libdelirium_physics.so
python ports/native093/test_support_restore.py build/native093/target/debug/libdelirium_physics.so
```

The SDK embeds Arena's current character, rather than the previous generic body.
`install_godot.py` additionally copies the profile/character and updates the host's
idle entries in both JSON and existing packed animation banks. Animated idle
uses the existing host pathway; it is not forced over native physical reactions.

The existing source-based ArmPlacement, protection ownership and support recovery
extensions remain. Full original Shield/ImpactPredictor, physical HeadAvoid
routing, universal recovery, animal integration and full game parity are still
incomplete. Missing Shield pose input is reported; no automatic NMBrace substitute
or dodge is introduced. See the root README for credits and scope.

GitHub builds Linux/Android ARM64 and Windows SDKs and tests the supplied data.
The same workflow produces longer 3D solver showcases. These are SDK artifacts,
not a complete Arena app; Arena's bridge must be rebuilt separately.
