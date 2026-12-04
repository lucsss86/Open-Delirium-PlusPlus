# How Open Delirium++ is made

## Start with the engine, then connect it

Delirium is the physics engine that does the difficult body work: articulated
rigid parts, contacts, joints, muscles and native character reactions. It is
written in Rust. Open Delirium++ extends that project; the “++” means additions,
not a conversion of the engine to C++.

Our native milestone compiles the actual upstream 0.9.3 source and SDK. Earlier
Godot work could update the host while retaining an older SDK. This milestone
instead prepares a fresh, hash-verified 0.9.3 tree, applies a small overlay and
builds the engine library itself. `nm_core_version()` reports 903. The separate
`nm_version()` remains upstream ABI version 100, so that number is not evidence
that the old physical core is still running.

The older no-game playroom in the root source and the new native SDK are distinct
build paths. The current native work is on `native-093-network`, under
`ports/native093`. Building the legacy root room does not select that SDK.

## Why the stand-in table needed migration

The inherited no-game fork supplies an authored body and estimated numerical
values. Those values are useful for a game-independent runtime, but they are
not proof of matching GTA IV's original tuning.

In 0.9.3, new number records were inserted into the table. Copying old values by
index would move numbers into the wrong places. The migration compares each
complete map record instead. It matches 1,096 inherited records into the new
1,107-entry table. All 613 statically referenced physics-core slots have values.
Four new solver constants are explicitly provisional. The preexisting 157
unresolved parser-only slots remain reported, rather than called reconstructed.

No executable is needed by the provisional startup path. The upstream legitimate
game-data loader remains available in its original code; this extension provides
a separate stand-in-data feature. Private game resources and the supplied
reference SDK are kept outside the source repository.

## What the behaviour network does

“Network” here means coordination between behaviours, not internet networking
or multiplayer. Each actor has its own small controller. It observes support,
body orientation and motion, receives the host's hazard packet, and decides
whether its protection requests may write to the limbs.

The status categories are Idle, Disturbed, Airborne, Fallen and Get-up request.
They are not five new animation clips. In particular, Get-up request is an
output for the host; the network does not implement a complete original get-up
controller. Existing animation, combat and freefall controllers still have
responsibilities of their own.

When another owner is active, the protection layer yields. The native SDK checks
shots, grabs, brace/high-fall tasks and other busy states. Godot integration also
supplies a late external lock after host controllers have run. Old hazard packets
expire while locked, so releasing a lock does not revive an obsolete target.

```mermaid
flowchart TD
    S["World and body samples"] --> N["Network and ownership gate"]
    N --> A["ArmPlacement requests"]
    A --> P["Native IK, muscles and solver"]
    B["Native balance and priority tasks"] --> P
    P --> S
```

## How object protection reaches the muscles

The host supplies a target point, surface normal, velocity and danger information.
The native extension ports the supplied ArmPlacement calculation, including its
reach rules and importance calculations. An authored adapter converts those
requests into Delirium's existing IK and joint-muscle targets. The body stays in
the native solver; the Godot layer does not replace it with a second character.

The calculation was checked against compiled supplied original C++ in 512 cases.
HeadAvoid's update math was separately checked in 512 cases. The reported maximum
absolute errors were approximately 0.00000024 and 0.0 respectively. These tests
use type adapters and identity dimensional scaling. They do not prove the whole
original graph, collision perception, limb solver or game is reproduced.

Source-based HazardResponse/Awareness decisions and part of ShieldManagement are
also present. **Full Shield is unfinished:** its intended pose input and more
quaternion/spine routing are still needed. The status API reports a missing pose.
It does not silently call NMBrace instead. HeadAvoid's physical head/spine adapter
is also incomplete; compiled update math is not the same as a working full module.

## Why balance recovery is separate from get-up

A fallen flag may remain latched after an actor is placed upright. If the feet
provide support and the trunk is upright with moderate motion, the network can
restart native BodyBalance on that same actor. It uses a short support gate;
waiting for fully settled idle can let a limp body collapse before balance starts.

```mermaid
flowchart TD
    U["Upright body with foot contact"] --> G{"Support and motion gates pass?"}
    G -->|Yes| B["Restart native BodyBalance"]
    G -->|No| W["Continue native reaction and observation"]
    B --> S["Same actor and physical joints"]
    W --> U
```

This is not a universal stand-up method. The showcase explicitly places an actor
upright as test setup. Other postures and controller histories need more work.

## Where the pieces come from

| Source | Contribution | Runtime relationship |
| --- | --- | --- |
| [PVCPC/delirium-physics](https://github.com/PVCPC/delirium-physics) | Upstream Rust engine, physics, native tasks, SDK, playroom and 0.9.3 source | Actual engine dependency; original credit retained |
| [ronokopl/delirium-physics-no-game](https://github.com/ronokopl/delirium-physics-no-game) | Inherited stand-in data/body and legacy no-game playroom work | Basis of this fork's standalone data |
| [lucsss86/OpenPhoria](https://github.com/lucsss86/OpenPhoria) | Earlier project and behaviour-network design lineage | Design history, not a separate C++ runtime linked into this SDK |
| User-supplied EuphoriaRuntime reference | Original C++ reference for selected protection calculations and differential tests | Private analysis input; whole SDK not vendored or required by ordinary replay tests |
| Godot | Host scene, tools, UI and integration target | Uses the C ABI and native library |
| [NVIDIA Kimodo](https://github.com/nv-tlabs/kimodo) | Get-up-generation pipeline credited by the inherited no-game fork | Legacy motion provenance; not used to generate the new native showcase poses |

Preserve [the upstream credits](../CREDITS.md) and [GPL-3.0-only license](../LICENSE).
The project is a modified fork, not an official NaturalMotion, Rockstar, Take-Two
or upstream Delirium release. Supplied reference SDKs and private assets retain
their separate provenance; they are not presented as assets created by this fork.
