# Open Delirium++ — Native 0.9.3

**Native footing and V22 sandbox integration:** turn steps through DBM, timer-free support recovery, PSAnimateStable physical arms, native hazard head avoidance, and player tool freelook. [Implementation, evidence and remaining gaps](docs/NativeFootingStable.md).

**BodyTurn** adds optional physical whole-body and upper-body steering for standing and locomotion integration. [Controls, actuator details and limits](docs/BodyTurn.md). The checked-in SDK libraries include BodyTurn and PSAnimateStable; build identity and hashes are recorded in `SDK/validation/current-build.json` and `SDK/SHA256SUMS`.

**PSAnimateStable** adds optional muscle-driven procedural animation with adaptive, balancer-priority and developer-controlled ownership. [Integration guide](docs/PSAnimateStable.md). The checked-in SDK libraries include PSAnimateStable; build identity and hashes are recorded in `SDK/validation/current-build.json` and `SDK/SHA256SUMS`.

Native hazard/object-bracing and reusable quadruped modules are now added to the 0.9.3 no-game source. See [implementation, evidence and remaining work](docs/NATIVE-HAZARD-BRACE-ANIMALS.md). The checked-in SDK libraries now include these APIs; their exact CI source and checksums are recorded in `SDK/validation/current-build.json` and `SDK/SHA256SUMS`.

The actual Delirium 0.9.3 native SDK with the current GTA IV-derived idle profile, instant-contact recovery and adaptive protection network.

## Repository layout

| Folder | Contents |
| --- | --- |
| [SDK](SDK/) | Current native source/build kit and matching tested Android, Linux and Windows SDK libraries. |
| [Delirium-Sandbox](Delirium-Sandbox/) | Destination for the complete Godot sandbox; the import instructions explicitly identify whether the project archive has been transferred. |
| [docs](docs/) | Native physics showcases from the preceding Arena-data build. |
| [tools](tools/) | Showcase recording and rendering tools. |

The canonical current build kit is inside SDK/build-kit. Old source and prior builds remain in Git history rather than as active alternative engines.

## Recovery changes

- Native same-body balance handoff on the first suitable physical foot contact.
- Upward-facing world/prop contact manifolds rather than the exclusive generic collision mask.
- Recovery latch so native balance can choose to fall without constant restarts.
- Persistent compact arm protection, weighted against current balance demand, with smooth release.
- The GTA IV hybrid idle and original native reaction priority remain intact.

[Successful Recovery build](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47530322848) · [SDK documentation](SDK/README.md) · [Sandbox import](Delirium-Sandbox/README-IMPORT.md)

The archived native libraries match the Recovery project byte-for-byte. Native tests passed. Full in-game performance, UI and device execution are not verified by these native tests.

## Build

```sh
python SDK/build-kit/ports/native093/prepare.py --output build/native093
cargo build --locked --manifest-path build/native093/Cargo.toml -p delirium-sdk --features hybrid
```

The SDK build workflow is available from Actions, and runs when the canonical build-kit source/data changes. The archive workflow imports the exact already-built SDK without rebuilding it. Previous rendered showcases are preserved; they predate this recovery update.

## Previous native showcases and background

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
[data provenance](SDK/build-kit/data/arena/provenance.json) and
[the native integration kit](SDK/build-kit/ports/native093/README.md).


