# Open Delirium++

**Real-time active ragdolls, without a GTA IV installation.**

Open Delirium++ is a standalone, modified edition of [PVCPC's Delirium Physics](https://github.com/PVCPC/delirium-physics) 0.9.3. It keeps Delirium's native Rust Euphoria reconstruction, articulated physics, muscle system and original-style behaviour controllers, then adds a no-game SDK profile, new procedural controls and a Godot integration.

Homer doesn't need a pre-baked animation to react to a push. His muscles, joints, physical contacts and balance controller work together at runtime.

## Fred in Delirium Sandbox

Eight real native SDK tests, captured from Godot 4.7.2's 3D viewport without HUD. Fred uses the blue #5C78C4 skin. No replacement solver, animated landing, or scripted reaction pose is used in these captures.

| Light push and corrective balance | Heavy push |
| :---: | :---: |
| ![Light push and corrective balance](docs/showcase/balance.webp) | ![Heavy push](docs/showcase/heavy-push.webp) |

| Sustained moving-block contact | CatchFall after a push |
| :---: | :---: |
| ![Sustained moving-block contact](docs/showcase/object-brace.webp) | ![CatchFall after a push](docs/showcase/catch-fall.webp) |

| Actual sandbox pistol hit | Moving ball contact |
| :---: | :---: |
| ![Actual sandbox pistol hit](docs/showcase/pistol.webp) | ![Moving ball contact](docs/showcase/floating-ball.webp) |

| 48-step staircase roll | Physical flip landing and balance restoration |
| :---: | :---: |
| ![48-step staircase roll](docs/showcase/stair-roll.webp) | ![Physical flip landing and balance restoration](docs/showcase/flip-landing.webp) |

The block displaces Fred by 3.09 m, the pistol hit reduces simulated health from 200 to 175, and the flip test restores balance within two captured frames (about 67 ms) of detected upright foot contact. The CatchFall test explicitly requests the native behaviour; it is not a test of automatic selection. [Test setup and full validation results](docs/showcase/README.md).

## No GTA IV required

Upstream Delirium normally reads tuning numbers from the user's GTA IV executable and loads its character and animation resources from the installed game. Open Delirium++ provides a separate **hybrid / no-game** SDK path with a supplied standalone numerical profile and character input instead.

The hybrid SDK does not need GTAIV.exe, a GTA IV installation, an Xbox disc or a running game process. It can be compiled and integrated directly into another application. The numerical profile is explicitly **provisional**; it is not a claim that every original GTA IV value or behaviour has been reproduced exactly. Legacy game-backed loaders and Playroom paths remain in the inherited source and are not automatically converted to standalone operation.

## What's different?

| | Upstream Delirium 0.9.3 | Open Delirium++ |
|---|---|---|
| Engine | Native Rust active-ragdoll engine | Same engine, extended |
| Game dependency | Own GTA IV copy for original runtime data | Standalone hybrid SDK profile |
| Native behaviours | Balance, brace, shot, grab, catch fall and more | Retained; exposed alongside new controls |
| Object awareness | Original reconstructed behaviour paths | Additional native hazard sensing and arm protection |
| Footing and recovery | Existing balance/recovery logic | Contact-driven, same-actor support restoration with a recovery latch |
| Body control | Existing native turning and animation integration | Optional BodyTurn and PSAnimateStable ownership policies |
| Integration | SDK and original Playroom | Hybrid SDK, additional C APIs and Godot sandbox bridge |

### The native core

Delirium's reconstructed DynamicBalancer, BodyBalance, BraceForImpact, Shot, HighFall, CatchFall, Grab, HeadLook, Foetal, Flinch, Windmill and other behaviours still run on its shared native effectors, muscular system and articulated physics solver. This is not a second Euphoria simulator layered on top of Delirium.

### Added systems

- **Hazard awareness and object bracing:** moving-object queries, relative impact ranking, hand placement, contact cushioning and head avoidance. Compatible requests blend into native muscle targets.
- **Instant-contact balance recovery:** supported physical footing can rearm native balance on the same character without a fixed recovery delay; a latch prevents repeated forced restarts. This is not an autonomous get-up animation.
- **BodyTurn:** optional physical heading control, native corrective turn steps and upper-body steering.
- **PSAnimateStable:** procedural muscular animation with adaptive, balancer-priority and developer-controlled ownership.
- **Native SDK controls:** additional APIs for support, hazard status, protection, animation and turning, plus reusable experimental quadruped modules.

## How it works

```mermaid
flowchart TD
    A[Physical feedback and object inputs] --> B[Native behaviours and optional protection network]
    B --> C[Shared joint effectors and ownership]
    C --> D[Native muscles and articulated physics]
    D --> A
```

Native controllers retain their own state and priorities. The optional extensions coordinate requests instead of replacing the physics solver. Some protection modules are based on later NaturalMotion reference calculations and adapted to Delirium; they are not asserted to be original GTA IV routines.

## Build the standalone SDK

Install a Rust toolchain compatible with the workspace (the last verified CI used Rust 1.100.1). From the repository root:

```sh
cargo build --locked -p delirium-sdk --features hybrid --release
cargo test --locked -p delirium-sdk --features hybrid --test hazard --test psanimate --test bodyturn
```

Use the hybrid SDK initialization API (`nm_unlock_own`) and the supplied character/profile. The ordinary game-backed loader is not the no-game entry point. See [SDK setup and tested libraries](SDK/README.md) and [native API header](crates/delirium-sdk/include/open_delirium_behaviours.h).

Prebuilt Linux, Windows and Android ARM64 libraries are kept in [SDK/bin](SDK/bin/). Their hashes and exact tested source/build identities are in [SDK validation](SDK/validation/). The SDK needs a host for world geometry, update calls, input and rendering; it is not a standalone executable game.

## Repository layout

The Rust workspace follows upstream Delirium's organization:

```text
.
├── Cargo.toml           # Rust workspace
├── Cargo.lock
├── crates/
│   ├── delirium/        # Physics, muscles and native behaviours
│   ├── delirium-data/   # Data and numerical profile loaders
│   ├── delirium-sdk/    # Native SDK and hybrid API
│   ├── delirium-room/   # Inherited Playroom
│   └── skate-*/         # Inherited skate crates
├── vendor/              # Inherited patched dependencies
├── SDK/                 # Prebuilt libraries, profile, validation, reproduction kit
├── Delirium-Sandbox/    # Godot bridge and integration patch
├── docs/                # Documentation and native showcases
└── tools/               # Showcase tooling
```

The root workspace is the maintained source. The historical upstream reconstruction recipe in `SDK/build-kit/` is retained for provenance and reproduction, not as a second maintained engine.

## Native Playroom

The original Rust/Bevy Playroom is being ported to the same standalone SDK profile and shared native protection network. See [Playroom build and controls](docs/Playroom.md) and the [build/release workflow](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/workflows/playroom-release.yml). Releases are published only after the Windows and Linux builds pass their no-game physics smoke checks.

## Delirium Sandbox

The [Godot integration](Delirium-Sandbox/README-IMPORT.md) connects the native SDK to a lightweight sandbox. This repository contains bridge source, selected gameplay scripts and matching native libraries; the complete playable project lives separately in [Delirium Sandbox](https://github.com/lucsss86/Delirium-Sandbox). The bridge folder is not a complete game distribution.

## Documentation

- [Native hazard bracing and animals](docs/NATIVE-HAZARD-BRACE-ANIMALS.md)
- [Native footing and recovery](docs/NativeFootingStable.md)
- [BodyTurn](docs/BodyTurn.md)
- [PSAnimateStable](docs/PSAnimateStable.md)
- [Validation and known limitations](SDK/build-kit/ports/native093/VALIDATION.md)
- [Upstream documentation](https://github.com/PVCPC/delirium-physics/tree/main/docs) — game-backed instructions there apply to upstream, not our hybrid setup.

## About the project

I'm a 15-year-old fan of NaturalMotion's Euphoria and dynamic motion synthesis. This started with Nervelab, then PhysHavoc, experimenting with Morpheme Connect and Euphoria, and Euphorix. Open Delirium++ is the next step: taking the already incredible native Delirium engine and making it easier to experiment with and integrate without launching GTA IV.

## Credits and license

Built on PVCPC's [Delirium Physics](https://github.com/PVCPC/delirium-physics), with standalone-data work credited to [ronokopl's no-game port](https://github.com/ronokopl/delirium-physics-no-game) and the contributions listed in [CREDITS.md](CREDITS.md). GPL-3.0-only; upstream notices are preserved. This is an independent modification, not affiliated with Rockstar Games, Take-Two or NaturalMotion. No GTA IV executable is bundled. Full game parity, complete original hazard prediction/shielding and device gameplay validation are not claimed.
