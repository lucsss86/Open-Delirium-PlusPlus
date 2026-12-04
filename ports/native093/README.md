# Actual Delirium 0.9.3 native hybrid

This compiles the verified upstream **v0.9.3 engine and full SDK**, including its
native Euphoria modules, into one library. The source archive SHA-256 is
`ed1daba4839da68f5d5f8c6e93ceb313d6e2b5e306540966bd0ae8acc2b7c7c6`.
It does not use the old SDK behind a new Godot version label.

## Standalone data

The old hybrid's 1,096 number records map by **exact record identity**, because
0.9.3 inserts records and shifts their indices. The new table has 1,107 entries;
all 613 physics-core references have values. Four new solver values are clearly
identified engineering stand-ins. Seven new nonphysical/literal entries are
accounted for separately. The preexisting 157 unresolved parser-only values
remain reported. Original numerical parity is unverified.

No GTA IV installation, executable lookup, executable validation, or execution
is required by this build. The original legitimate executable loader remains
upstream; the Godot hybrid uses the opt-in provisional data feature instead.

## What the native protection extension does

| Component | Current implementation and evidence |
| --- | --- |
| ArmPlacement | Supplied source calculation port, actual native Delirium IK/muscle adapter; 512 original C++ differential cases |
| HeadAvoid | Supplied source **update math**, including its rational smoothing helper; 512 original C++ differential cases; no head/spine avoidance force adapter yet |
| HazardResponse/Awareness | Source-based shield strategy and hazard-level calculations; host supplies geometric perception; full original ImpactPredictor not ported |
| ShieldManagement | Timer, support weighting, direction/yaw selection subset; explicit shield-pose API; full quaternion/spine request pipeline remains incomplete |
| BodyBalance | Actual upstream native balancer; same-body reactivation after confirmed upright support |
| Network | Authored per-actor Idle/Disturbed/Airborne/Fallen/GetUp governor; transient arm requests and native/external task preemption |
| Physics | Single upstream body/solver/muscle system; native shot, grab, brace and high-fall tasks take priority |

Proximity protection never calls NMBrace, justbrace or the old authored wall IK.
A missing Shield pose is exposed in status slot 9; no substitute pose is claimed
as original. Optional caller-supplied poses use relative joint follows, not
world-transform teleportation. They are released only if the network's writes
still match, preserving foreign controller changes. Detached limbs are skipped.
Native head-look stays with the existing host gaze controller.

Automatic authored dodge and hazard sidestep are disabled. The actual native
balancer retains its corrective stepping. Manual impact-brace tasks remain.

## Build and run

From a checkout of this repository (its root supplies the existing no-game data):

```sh
python ports/native093/prepare.py --output /tmp/native093
cargo test --locked --manifest-path /tmp/native093/Cargo.toml -p delirium-data --features provisional --lib
cargo build --locked --manifest-path /tmp/native093/Cargo.toml -p delirium-sdk --features hybrid
python ports/native093/test_native.py /tmp/native093/target/debug/libdelirium_physics.so
python ports/native093/tests/replay_protection.py /tmp/native093/target/debug/libdelirium_physics.so
```

CI additionally builds the **complete SDK for Android ARM64** and publishes
both libraries, source/provenance and test reports. It does not omit core modules
or replace them with Godot physics. `nm_core_version()` is 903; `nm_version()`
is the unchanged upstream SDK ABI number 100.

With the user's supplied 0.92-Modes Godot project restored through the
Homer/SandboxPlayer patches:

```sh
python ports/native093/install_godot.py /path/to/project --linux-sdk /tmp/native093/target/debug/libdelirium_physics.so --android-sdk /tmp/native093/target/aarch64-linux-android/release/libdelirium_physics.so --ndk-bin /path/to/ndk/toolchains/llvm/prebuilt/linux-x86_64/bin
```

The installer preserves the sandbox and adds the API, source protection route,
late ownership arbitration and Linux/Android native bindings. The original game
assets are supplied privately by the user and are not added to this kit.
Default Full Delirium uses the new controller. Legacy optional external-runtime
modes retain their existing host ownership and lock this native protection
network; their complete replacement by the new graph remains work to do.

For independent original-source comparison, provide the user's EuphoriaRuntime.zip:

```sh
python ports/native093/tests/differential_placement.py --help
```

The test compiles the **actual supplied C++ algorithms** with test type adapters
and compares them with the compiled Rust SDK. It does not compare against a
second hand-written approximation. Committed sampled vectors allow ordinary CI
regression replay without redistributing the reference SDK.

## Limits and remaining work

- Full original ImpactPredictor, BraceChooser/ArmBrace, Shield quaternion/spine
  routing and intended ShieldPose asset wiring are incomplete.
- The full original Morpheme limb solver is not used: the adapter consumes the
  source requests through Delirium's native joint/muscle solver.
- Existing animation/get-up/freefall/combat host controllers remain delegated;
  not every controller is reconstructed or exclusively scheduled by this graph.
- Playroom-only Bevy rendering/model importer/animal/furniture UI is not ported
  just by compiling the physics SDK.
- Android libraries are compiled; device stability, visuals and GTA-game parity
  require separate testing. No full Euphoria parity or finished reconstruction
  is claimed.

Original upstream license/attribution is preserved in prepared full-source
artifacts. No proprietary game binary, extracted asset or whole reference SDK
is committed here. Keep supplied game resources outside the source repository.

Windows x86-64: `install_windows.py` adds the compiled SDK DLL and native bridge
using LLVM-MinGW. The full SDK was also cross-compiled for
`x86_64-pc-windows-gnullvm`; PE imports/entrypoint were inspected. Running the
Windows executable on a Windows machine is still required for device validation.
