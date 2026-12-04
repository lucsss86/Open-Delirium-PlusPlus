# Native 0.9.3 milestone evidence

- Exact upstream source archive checked by SHA-256; fresh preparation produces
  byte-identical Rust files to the compiled source tree.
- Whole delirium-data / delirium / delirium-sdk dependency build, hybrid feature;
  Linux native, Android ARM64 release and Windows x86-64 gnullvm release.
- All 106 SDK symbols referenced by the Godot bridge resolve; native SDK exports
  211 nm_* entrypoints, including the new network and protection diagnostics.
- Three data tests pass. All 613 statically referenced physics number slots have
  values; all 1,096 inherited records match exactly despite shifted indices.
- Original C++ ArmPlacement vs compiled Rust SDK: 512 cases, maximum absolute
  error 2.384185791015625e-7. Original HeadAvoid update: 512 cases, maximum error
  0.0. These comparisons use identity dimensional scaling and test type adapters,
  not the entire original limb solver, graph or collision-query subsystem.
- Ordinary CI replays 64 sampled vectors per module without reference assets.
- Actual native solver tests on authored no-game body and supplied Fred rig:
  353 frames each, upright support, actual muscular hand movement, impulse
  response, explicit external lock and actual native ShotTask preemption.
- Godot 4.7.2 loads the actual native GDExtension: 301-frame test passes, with
  no script errors or mocked physics. Native balancing, hand response, clear
  hazard and external lock all tested.
- Full Godot sandbox, 5 seconds of physics: stationary nearby prop reaches the
  authored perception adapter and original-source native arm-request math;
  protection importance reaches 1.0 while the native network remains supported.
- A fresh restoration of the supplied hybrid plus patches produces identical
  bridge and host scripts through install_godot.py. Both C bridges compile with
  -Wall -Wextra -Werror. Portable size_t fixes the Windows LLP64 ABI.
- Signed Android APK exported and its v2/v3 signatures verified. Embedded SDK
  identity is checked against the compiled ARM64 library. Windows application
  exports with both required DLLs; PE imports and GDExtension entrypoint checked.
- GitHub Actions run 47430607065 passed Linux native tests, regression vectors
  and full Android ARM64 build. Runtime/device checks are not Android emulation.

Limits: Windows/Android device execution not tested. Full sandbox shutdown still
reports reference/resource leaks; the isolated native GDExtension test exits
cleanly. No original-game numerical parity, full Shield pipeline, full
ImpactPredictor, original Morpheme limb solver or complete Euphoria recovery
is claimed. See README for module-by-module scope and required pose input.

Final recovery regression: real 180 N.s head impulse produces the native fallen
state. Externally placing that same body upright is only the pickup test setup;
the network must re-enable balance without actor replacement/get-up/task reset.
It passes on the no-game fixture (375 frames) and supplied Fred rig (379 frames).
A separate recovery-support timer accepts contact while landing, rather than
waiting for settled idle until the limp body has already collapsed. Hazards
expire while externally locked, and support timers reset when ownership yields.
