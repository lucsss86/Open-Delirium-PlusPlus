# Open Delirium++

**The actual Delirium 0.9.3 native SDK, with Arena's current hybrid data and the
behaviour-network additions. No GTA IV executable or installation is required.**

`main` is now the only supported build path. The old 0.7.0 source tree, launcher
scripts and build workflows have been removed from the current tree. Old commits
remain in Git history; they are not alternative active builds.

## This data-only update

The engine and behaviour algorithms are unchanged. The inputs now come from the
supplied **Delirium-Arena.zip**:

- The exact `gta1040-expanded` hybrid number profile.
- Arena's 21-part body, joints, bounds, masses, inertia and idle/bind reference.
- The retargeted GTA IV idle entry: 31 frames, one second, 147 values per frame.
  The Godot installer updates the existing idle animation-bank entry. Physical
  balance remains physical; an animation is not forced over native reactions.

The number profile has 49 text changes, but they round to the same typed engine
values as before. The meaningful default-body/idle changes are carried in the
character and idle data; replacing decimal strings alone would not restore them.
[Input hashes and details](data/arena/README.md).

## Builds

Open [Actions](../../actions) → **Open Delirium++ 0.9.3**. GitHub compiles and tests
Linux, Android ARM64 and Windows SDKs. Artifacts:

- `open-delirium093-sdk`: Linux/Android libraries, Arena data, reports and complete
  prepared 0.9.3 source.
- `open-delirium093-windows-sdk`: Windows native DLL.
- `open-delirium093-showcases`: longer 3D renders and actual solver traces.

These are SDK builds, not a complete Arena APK or sandbox executable. Arena still
needs its bridge rebuilt against the new SDK. The installer carries its supplied
profile, body and idle entry into the host without adding the whole Arena archive.

The small repository contains the current data and overlay/build kit. The
hash-verified upstream 0.9.3 source is prepared at build time and included in the
SDK artifact. No 0.7.0 engine is used as a build dependency.

```sh
python ports/native093/prepare.py --output build/native093
cargo build --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid
```

## Longer native showcases

GitHub regenerates these from the latest SDK and Arena data. Each is **18 seconds
at 1280 × 720**, with real 3D bodies and live controller status. The first updated
run must finish before its media appears here.

![Native protection and object contact](docs/showcase/placement.webp)
![Behaviour ownership](docs/showcase/ownership.webp)
![Native push, fall and shot reactions](docs/showcase/reactions.webp)
![Explicitly assisted balance recovery](docs/showcase/recovery.webp)

The orange box is also present in the native collision world. Hazards are supplied
by the test host; this is not the complete original ImpactPredictor. The recovery
scenario explicitly places the same actor upright as pickup test setup. It does
not claim an autonomous get-up. Green arms indicate native request importance.

## What the additions do

Delirium supplies the Rust active-ragdoll engine, joints, muscles, collision solver
and native reactions. Our extension adds weighted arm-protection requests,
per-actor behaviour coordination, ownership/expiry gates, supported same-actor
balance restoration and a Godot integration path. Automatic authored dodge is
disabled; native corrective stepping remains.

```mermaid
flowchart TD
    S["Body support and hazard input"] --> N["Network and ownership gate"]
    N --> A["Arm requests"]
    A --> P["Native IK, muscles and solver"]
    B["Balance and priority reactions"] --> P
    P --> S
```

The network coordinates behaviours, not multiplayer. Native/host priority tasks
can lock protection. Full Shield, physical HeadAvoid routing, original
ImpactPredictor/BraceChooser, universal pickup recovery, animals and full original
game parity remain unfinished. No animal features or solver changes are added by
this update. Device execution remains a separate check from compilation.

## Sources and credits

- [PVCPC/delirium-physics](https://github.com/PVCPC/delirium-physics): actual 0.9.3
  engine, tasks, SDK and source. Upstream GPL-3.0-only attribution is preserved.
- [ronokopl/delirium-physics-no-game](https://github.com/ronokopl/delirium-physics-no-game):
  inherited standalone-data work; the old engine/build is not retained here.
- [OpenPhoria](https://github.com/lucsss86/OpenPhoria): earlier project/network design lineage.
- User-supplied EuphoriaRuntime reference: selected protection calculations and
  original-C++ comparison evidence; the whole private SDK is not redistributed.
- User-supplied Arena: current hybrid numeric body/profile and retargeted idle.
- Godot: host integration. Python/ctypes and Blender/Pillow/FFmpeg: test recording
  and documentation rendering, not replacement physical animation.

See [CREDITS.md](CREDITS.md), [LICENSE](LICENSE),
[data provenance](data/arena/provenance.json) and
[the native integration kit](ports/native093/README.md).
