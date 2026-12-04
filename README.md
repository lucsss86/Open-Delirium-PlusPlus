# Open Delirium++

**Delirium's native character physics, extended with game-independent data,
behaviour coordination and a Godot integration path.**

A physical character should keep responding to the world while its behaviours
work together. Open Delirium++ builds on Delirium's existing joints, muscles and
reactions, then adds a coordinator for object protection, ownership and supported
balance recovery. The engine is still Rust; “++” means extensions, not a C++ rewrite.

> **Where the current work lives:** the native 0.9.3 build is on
> [**native-093-network**](https://github.com/lucsss86/Open-Delirium-PlusPlus/tree/native-093-network),
> under `ports/native093`. The default `main` branch still contains the older
> no-game playroom source. Building that legacy room does not automatically select
> the new SDK. This README documents both paths and labels the difference.

## See the additions

These are **new diagnostic renders of actual native solver output**, using the
bundled authored no-game mannequin. They are not AI-generated motion, captured
GTA footage or Arena screenshots. The target crosshair is a supplied SDK input,
not a colliding prop. All poses except the explicitly labelled pickup setup
come from the native simulation.

### Object protection through native muscles

![Source ArmPlacement running through native muscles](docs/showcase/placement.webp)

The host supplies a nearby target. A ported ArmPlacement calculation produces
weighted requests, and Delirium's existing IK and muscles move the arms while
native balance remains active. This run measured roughly **6 cm of hand motion**.
It is an isolated arm-response test, not a finished full-body Shield demonstration.

### Behaviours taking turns instead of fighting

![Protection yields to another owner](docs/showcase/ownership.webp)

A higher-priority external owner locks protection. Its arm-request weights fall
to zero, the body keeps simulating, and the old hazard expires. A fresh request
is required before protection resumes. “Network” means behaviour coordination
here, not multiplayer or internet networking.

### Balance after an assisted pickup

![The same actor resumes native balance after explicit upright placement](docs/showcase/recovery.webp)

An impulse triggers the native fallen state. The test then **explicitly places
that same actor upright** to represent an assisted pickup. Native BodyBalance
resumes without actor replacement. This is not an autonomous get-up animation
or a claim that every fallen pose can recover this way.

[Showcase details, measurements and exact test setup](docs/showcase/README.md)

## What Delirium is

[Delirium Physics](https://github.com/PVCPC/delirium-physics) is the upstream Rust
project reconstructing Euphoria-style active-ragdoll character physics. It
provides the articulated body, native balancing and reaction controllers, physics
solver, SDK and original playroom. An active ragdoll uses joint drives and muscle
control to respond physically rather than displaying only a fixed animation.
Animation can still participate in locomotion, get-up and other host-controlled
activities; this project does not claim that all character movement is unanimated.

Open Delirium++ is a **modified fork**, not an official upstream release or a
finished replacement for all of GTA IV's Euphoria. It is not affiliated with
NaturalMotion, Rockstar Games or Take-Two Interactive.

## What this fork adds

| Addition | What it does today |
| --- | --- |
| Actual 0.9.3 native build | Compiles verified upstream 0.9.3 engine/SDK source, rather than updating only a host version label |
| Stand-in number migration | Maps the inherited data by complete record identity despite shifted indices; labels provisional values |
| Authored behaviour coordinator | Tracks Idle, Disturbed, Airborne, Fallen and Get-up request status per actor |
| Source-based ArmPlacement | Calculates protective arm requests and feeds them into Delirium's native IK/muscles |
| Hazard/shield decision work | Adds source-based hazard decisions and a subset of ShieldManagement; full Shield remains unfinished |
| Ownership and expiry | Yields to native/host tasks and prevents stale hazards from returning after a lock |
| Supported balance recovery | Restarts native balance on the same actor when the support and motion gates pass |
| Removed automatic dodge | Disables the authored automatic dodge/sidestep; native corrective balance stepping remains |
| Godot integration kit | Exposes the native API and adds late host ownership checks; preserves the existing sandbox integration path |
| Reproducible evidence | Native tests, source-comparison records, fresh solver traces, render scripts and CI artifacts |

```mermaid
flowchart TD
    S["Body support and hazard input"] --> N["Behaviour network and ownership"]
    N --> A["Weighted arm requests"]
    A --> P["Native IK, muscles and physics"]
    B["Balance and priority reactions"] --> P
    P --> S
```

The coordinator does not create a second physical character. Existing native
shots, grabs, brace/high-fall tasks and registered host owners take priority over
its protection writes. Existing animation, combat, freefall and get-up controllers
still have responsibilities; the whole sandbox is not exclusively scheduled by
this small graph yet. Get-up status is a **request**, not a complete new get-up solver.

## How it was built, in plain language

We start from the actual upstream 0.9.3 source archive, verify its hash, apply a
small native overlay and compile the SDK. The inherited no-game fork supplies an
authored body and stand-in numerical profile. New table records shifted the old
indices, so the preparation script matches records by identity instead of copying
numbers into potentially wrong slots.

The protection work uses selected calculations from the user-supplied C++
reference. Those calculations are ported into Rust and checked against the
compiled reference code. An authored adapter connects their output to Delirium's
existing limb IK and muscle drives. Godot supplies scene information through the
C ABI; the body continues to run in the native engine.

This is a **Morpheme-inspired coordination design**, not a recovered original
Morpheme graph or its original limb solver. The supplied reference SDK is private
analysis material, not a bundled runtime dependency or a downloadable game asset.

[Read the implementation story and diagrams](docs/how-open-delirium-is-made.md)

## Where the code and data come from

| Project or resource | What we use it for |
| --- | --- |
| [PVCPC/delirium-physics](https://github.com/PVCPC/delirium-physics) | Upstream engine, native tasks, SDK, playroom and verified 0.9.3 source |
| [ronokopl/delirium-physics-no-game](https://github.com/ronokopl/delirium-physics-no-game) | Inherited authored body, stand-in values and legacy no-game startup/motion work |
| [lucsss86/OpenPhoria](https://github.com/lucsss86/OpenPhoria) | Earlier project and behaviour-network design lineage; not a separately linked C++ runtime |
| User-supplied EuphoriaRuntime reference | Original C++ comparison input for selected protection calculations; whole SDK is not vendored |
| [Godot](https://godotengine.org/) | Scene/UI host and native integration target |
| [NVIDIA Kimodo](https://github.com/nv-tlabs/kimodo) | Motion-generation pipeline credited by the inherited no-game fork; not used to generate these new solver traces |

Rust/Cargo, the upstream math/serialization dependencies and the C bridge make
the runtime build possible. Python/ctypes records the showcases; Pillow, NumPy
and Matplotlib render the documentation. Those rendering packages are not engine
or game-runtime dependencies. Original attribution remains in
[CREDITS.md](CREDITS.md), [LICENSE](LICENSE) and the prepared upstream source.

## What has been tested

The successful [native milestone workflow](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47433041846)
builds Linux and Android ARM64 SDK libraries and publishes the complete prepared
source, provenance and reports in **`actual-delirium093-native-sdk`**.

- Number migration tests cover record identity, physics-slot coverage and invalid inputs.
- Native solver tests exercise real muscles, impulse response, native ShotTask priority, external locks and stale-hazard expiry.
- The recorded source comparisons cover **512 ArmPlacement + 512 HeadAvoid update cases**. Ordinary CI replays sampled vectors without the private reference SDK.
- Previous Godot tests exercised the real GDExtension and a stationary-prop host scenario; the new animations above isolate the native SDK path.
- The fresh documentation run records **1,320 native physics frames** across three asserted showcase scenarios. [Results](docs/showcase/results.json) and full traces are included.
- Windows SDK/bridge cross-compilation and application export were performed in the preceding milestone. Android/Windows **device execution is still unverified** here.

The comparison errors concern individual calculations, not full-game parity.
The standalone values and body are provisional; physically plausible output is
not proof of identical original Euphoria reactions.

The new [Native solver showcases workflow](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47439271512) also passed on GitHub. It records fresh solver traces, checks the three scenarios and renders the animations automatically; its artifact is **`open-delirium-native-showcases`**.

## What remains unfinished

- Full original ImpactPredictor and BraceChooser/ArmBrace integration.
- Complete Shield pose/spine/quaternion routing. A missing pose is reported;
  proximity protection does **not** silently substitute NMBrace or justbrace.
- HeadAvoid's physical head/spine adapter. Its update math is compiled/tested;
  that alone is not a fully working avoidance behaviour.
- Universal balance recovery across arbitrary poses and controller histories.
  An exploratory prolonged floor-lift fixture did not establish successful recovery.
- Complete scheduling of every sandbox controller through the new network.
- Godot exposure of upstream animal/furniture/model-import/playroom features.
  **RDR2 animals are not added by these changes.**
- Arena migration, broader device testing and original-game numerical parity.

## Get the native build

1. Select [native-093-network](https://github.com/lucsss86/Open-Delirium-PlusPlus/tree/native-093-network).
2. Open the successful [Actions run](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47433041846).
3. Download **`actual-delirium093-native-sdk`** under Artifacts.

That artifact contains SDK libraries and source, **not a complete APK, Windows
sandbox app or Arena build**. Integrating it into an existing sandbox requires
rebuilding its bridge and using the integration kit. Linux CI binaries may need
a local rebuild when the host glibc is older than the runner's.

For a native build from source, check out that branch and run:

```sh
python ports/native093/prepare.py --output /tmp/open-delirium-native
cargo test --locked --manifest-path /tmp/open-delirium-native/Cargo.toml -p delirium-data --features provisional --lib
cargo build --locked --manifest-path /tmp/open-delirium-native/Cargo.toml -p delirium-sdk --features hybrid
python ports/native093/test_native.py /tmp/open-delirium-native/target/debug/libdelirium_physics.so
python ports/native093/test_support_restore.py /tmp/open-delirium-native/target/debug/libdelirium_physics.so
```

Godot installers, Windows notes, module scope and remaining work are described in
[`ports/native093/README.md` on the native branch](https://github.com/lucsss86/Open-Delirium-PlusPlus/blob/native-093-network/ports/native093/README.md).
The provisional build requires no GTA IV executable or installation. The ordinary
SDK showcase uses only the authored no-game fixture; private hybrid host assets
are separate and are not added to this source repository.

For the older no-game playroom, its controls, generated motions and historical
build instructions, see [README-legacy.md](README-legacy.md) and
[docs/no-game.md](docs/no-game.md). Those legacy instructions do not describe the
new Godot/native SDK milestone.
