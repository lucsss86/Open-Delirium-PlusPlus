# Native hazard awareness, object bracing and quadrupeds

This milestone extends **Delirium 0.9.3 no-game**, retaining the current Arena hybrid profile, GTA IV idle inputs, Recovery contact handoff and balance priority. It does not use GTAIV.exe or RDR2.exe. Original reference SDK files remain private and are not included in this repository.

## What runs

Enable the additional behaviour after normal SDK initialization:

```c
#include "open_delirium_behaviours.h"
nm_agent_hazard_awareness(agent, 1, 1); // perception + object bracing
```

The existing world stepping call now queries registered obstacle boxes and world triangles, predicts approaching contacts, selects the most urgent mass-weighted impact, and passes requests through the existing hazard response and native muscular arm controller. Nearby movement produces separate ArmPlacement requests. The host no longer needs to manufacture hazard packets for those registered shapes. The original manual packet API remains supported.

An imminent impact can produce an interception request; contact with the selected obstacle changes the arm branch to cushioning. Contact comes from the actual solver manifold, not a distance-only trigger. Balancing retains root ownership and reduces arm importance during corrective motion. Shot/grab/brace tasks and an explicit owner lock preempt this behaviour. Automatic dodge remains excluded, as requested.

```mermaid
flowchart TD
    A[Native world contacts] --> B[Impact prediction]
    B --> C[Hazard response]
    B --> D[Nearby movement]
    C --> E[Arm intercept or cushion]
    D --> F[Arm placement]
    E --> G[Balance and ownership arbitration]
    F --> G
    G --> H[Native IK and muscles]
```

## Reconstruction evidence and boundaries

| Component | Evidence and implementation | Remaining boundary |
| --- | --- | --- |
| Impact selection | Supplied `ImpactPredictorImpl.cpp`: effective mass, support-cylinder rejection, thin/fat probes, urgent multiple-impact test | Delirium triangle sphere sweeps replace PhysX patches; no curved/accelerating trajectory or original patch reliability model |
| Nearby object reactions | Original acceleration/distance selection and sensitivity formula | Acceleration is estimated from consecutive native velocities; original patch acceleration smoothing is not ported |
| Arm bracing | `ArmBraceImpl.cpp`, `ArmImpl.cpp`, `BraceDynamic.cpp`, `Brace.inl`, `ProcessRequest.cpp`: behind-back correction, feet-first hysteresis, mass-based interception, contact cushion and urgency/stiffness | Delirium's IK replaces Morpheme LimbControl; cushion root shift is calculated but root remains with balance; original spine feedback, reach cones, skin-width and full contact force mapping remain incomplete |
| Hazard response and shield | Existing source-based decision calculations remain connected | Compact Recovery guard remains an authored fallback when no shield pose is supplied; it is not the original ShieldPose |
| Head protection | Existing differential-tested HeadAvoid math remains available | Full physical head/look/dodge controllers are not added by this milestone |
| Network tuning | `Network_EuphoriaAndAnimation_v09_Tuned.mcn`, node `Protect1`; hash and all values in `morpheme-protect-tuning.json` | This is the user's supplied tuned network, not independently verified as an unmodified stock network; only listed applied controls run |

Applied protection values: hazard threshold **0.75**, object tracking radius **1 m**, close-movement sensitivity **0.5**, support ignore radius **0.5 m**, arm extension **1**, brace and placement weights **1**. SDK default probe radius **0.5 m** and runtime normal stiffness **16** come from the supplied generated behaviour/runtime source. Prediction horizon **1 s** is an integration setting; the authoring network's original Properties control-param connection has not been reconstructed. Static obstacles use an adapter mass sentinel of `1e10` (finite immovable approximation), not a recovered game mass. World axes and physical scales are adapted to Delirium's Z-up standard-character space.

The previous Recovery manual-packet path keeps its settings. The new native behaviour uses the supplied tuning for the controls above. This is a connected subsystem port with explicit adapter boundaries, **not full Morpheme/Euphoria parity**.

## RDR2 and extra modules

The upstream `crates/delirium-room/src/horse*.rs` controllers previously depended on the application. Their simulation portions are now available under **`delirium::animals`**, using the same native solver, without Bevy rendering, UI, RDR2 archive/key loaders or a game executable. Names, control logic and existing farm fixtures come from the pinned PVCPC Delirium 0.9.3 source; they are not new animal algorithms reconstructed in this update.

The SDK exposes Horse, Cow, Zebra, Llama, Pig, Sheep and Pug fixtures. These are the existing authored farm variants fitted to the shared horse articulation, not seven independently reconstructed species runtimes or original RDR2 art assets. Choose controller `0` for the upstream authored pose-hold/disturbance model or `1` for the existing **partial** RDR2 quadruped reconstruction. The latter still has fall/recovery and species-fit limitations. Finite simulation tests do not establish natural locomotion or game parity.

```c
float spawn[3] = {0, 0, 0};
NmAnimal *animal = nm_animal_create(world, 0, spawn, 0, 1);
// Check NULL and read nm_last_error on failure.
nm_animal_step(animal, world, 1.0f / 60.0f);
// Read frames into a renderer's own mesh/rig; no renderer is embedded here.
nm_animal_destroy(animal);
```

`nm_animal_frames(NULL output)` reports float capacity; the returned layout is world xyz + quaternion xyzw for each of 26 parts. `nm_animal_hit` applies damage and impulses, `nm_animal_set` exposes supported upstream tuning names, and `nm_animal_state` reports the controller state. Use the same initialized no-game profile and world scale as the humanoid SDK. The step adapter reads published humanoid capsules for animal collision; reciprocal animal-to-human/group island solving is not yet integrated into `nm_world_step_agents`. Do not present this sequential adapter as a completed unified multi-species solver.

All **25 existing extra human messages** from `extras`, `extras_fall` and `extras_held` were already compiled and registered in the SDK. They remain available through `nm_message_*` and normal parameter/task APIs: electrocution, injury/constraints, teeter/stumble/stagger/smart fall, balance collision reactions, injured ground/crawl, yank/drag/dangle/carry, buoyancy, anim pose/keyframes, windmill/arm hang, spine twist, wave/breathe, split body, shoot dodge and crush reaction. Their original `used=false` parameter flags remain exposed; these messages are not all complete and were not newly reconstructed here. Explicit shoot-dodge remains available as a requested task; automatic dodge is not added to hazard awareness.

## Validation and outstanding work

- [x] Build the reusable no-game SDK and fresh pinned-upstream preparation.
- [x] Compare BraceDynamic with **768 separately compiled original C++ cases**; maximum absolute error below `1e-7` on this toolchain.
- [x] Replay existing ArmPlacement and HeadAvoid sampled source comparisons.
- [x] Exercise native perception and actual muscular bracing without manual hazard packets; verify higher-priority ownership releases both arms.
- [x] Run all seven animal fixtures in both modes for 180 steps each, including a hit: **2,520 physical simulation steps**. This checks finite output and ABI operation, not species parity.
- [x] Check all 25 extra messages remain registered.
- [x] Preserve native balance, manual protection, ShotTask preemption and same-body support recovery regressions.
- [ ] Full original environment patch memory, acceleration prediction and reliability.
- [ ] Complete original arm/spine feedback, reach constraints, physical cushion root mapping and shield pose.
- [ ] Full physical head protection and original behaviour-network topology.
- [ ] Reciprocal animal/human group solve, locomotion validation and species-specific rigs.
- [ ] Live Windows/Android gameplay and visual/Godot integration acceptance.

The upstream core's own `cargo test -p delirium --lib` currently has unrelated pre-existing test-only errors (`single`, `GAME_ORDER`). The five new behavioural tests live in the SDK integration-test target so they exercise the production core without concealing or modifying those upstream failures.

## Build artifacts

The new workflow produces `hazard-brace-animals-sdk` (Linux, Android, complete prepared source and reports) and `hazard-brace-animals-windows-sdk`. The matching tested libraries are published in `SDK/bin`, with build identity in `SDK/validation/current-build.json` and checksums in `SDK/SHA256SUMS`. Original Recovery reports remain in `SDK/validation/recovery/`. [Download the standalone CI artifacts](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47686313508) for the complete prepared-source archive and reports.
