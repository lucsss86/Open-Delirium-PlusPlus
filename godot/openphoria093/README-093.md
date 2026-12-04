# Delirium hybrid 0.93 — OpenPhoria object reactions

This is an Android ARM64 Godot project update to your existing hybrid, using its
provisional replacements as requested. **0.93 is the host project's version. It
does not mean the retained SDK has been migrated to PVCPC's upstream v0.9.3.**

Open `project.godot` in Godot and export the Android preset. The supplied native
libraries target Android ARM64. Windows and Linux native libraries are not
included. No GTAIV.exe is included, executed, selected or validated at startup.
The packaged Fred, character profiles, animations and task parameters are reused.
Keep the project private: it contains your supplied game resources.

## Changes

- Removed automatic object dodging and sidestepping, including the native Dodge
  flag in every mode. Manual locomotion and combat decisions are retained.
- Close stationary or slowly moved props now qualify for object protection.
  Previously, closing speeds below 0.35 m/s were discarded.
- Close objects use the existing compact native wall/justbrace contacts and
  relative muscle targets. Fast approaching impacts start the existing native
  NMBrace task once, then update BraceForImpact's surface target. No generic
  flinch, teleport, second ragdoll, or separate physics solver is introduced.
- Explicit world-space targets avoid accidentally binding every object to native
  obstacle 0. Native NMBrace owns its own head-look child during impact bracing.
- Added OpenPhoria's authored five-state network, blended importance and limb
  ownership. It gates object protection, automatic get-up and freefall entry.
  Existing native balance restoration, ledge/grab, locomotion, landing and
  animation controllers remain responsible for their physical execution.
- Shot, fire, injury, get-up, grab, animation and other external task ownership
  preempt awareness. Owned brace cleanup does not stop all behaviours.
- Rebuilt the Android bridge. Its 97 required SDK symbols resolve. The native
  physics SDK, optional Morpheme library and game data retain their prior hashes.
- Restored missing patch dependencies and retained the base's live Skate mode;
  obsolete direct-Skate preloads no longer prevent the main script compiling.

Use Reactions → Nearby object reactions / Native NMBrace for incoming impacts.
Awareness → Inspect OpenPhoria network shows the selected actor's state and owners.
Full Delirium remains the existing default. Other integration modes are preserved;
the OpenPhoria awareness path runs when Delirium owns awareness.

## Authenticity and validation

The original NMBrace task and native Euphoria controllers are reused, not newly
reconstructed here. **The scene scanner, proximity thresholds and network are
authored policy, not a verified port of GTA IV's complete HazardAwareness code.**
The original-object-awareness reconstruction remains unfinished. The supplied
1.0.4.0 PE was inspected statically with pefile and Capstone 5.0.7. A candidate
NMBrace string reference was found; no complete function boundary or connected
hazard controller has been established. `tools/trace_gta_brace.py` reproduces the
bounded search without executing the game. Neither Ghidra nor Unicorn differential
validation is claimed for this update.

The selected `gta1040-expanded` profile remains provisional. Its prior audit
reports 104 local value matches and 602 external slots without semantic mapping;
other unresolved values retain the hybrid defaults. The input loader's reported
missing slots must not be confused with authentic game parity.

Godot 4.7.2 executed `tests/test_openphoria.gd`: the real GDScript network,
perception and dispatch paths are tested against an instrumented runtime double.
The tests cover stationary/approaching/receding/passing props, original-task
dispatch, ownership interruption, rearm, get-up, freefall and absence of dodge.
All project scripts also passed Godot's editor import/parse stage. Linux reports
the expected missing native extension because only Android binaries are supplied.
**Actual Android simulation, reaction appearance, frame rate and numerical parity
have not been tested. This is a testing project, not a verified finished build.**

Run: `godot --headless --path . --script tests/test_openphoria.gd`

Upstream Delirium: https://github.com/PVCPC/delirium-physics (GPL-3.0-only).
OpenPhoria policy source: https://github.com/lucsss86/OpenPhoria at `98dfed9`.
Retain the supplied LICENSE and upstream credits.
