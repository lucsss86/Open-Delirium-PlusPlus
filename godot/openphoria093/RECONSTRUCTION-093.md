# Reconstruction checklist — hybrid 0.93

## Implemented

- [x] Restore the hybrid's character, animation, task and provisional data.
- [x] Preserve the existing native physics SDK and optional Morpheme binary.
- [x] Remove repeated executable lookup/validation from hybrid startup.
- [x] Disable native automatic Dodge bit 64 in host and compiled bridge.
- [x] Remove the host's automatic avoidance walk/sidestep policy.
- [x] Detect nearby stationary props as well as approaching collisions.
- [x] Reuse native NMBrace for approaching impacts and compact contacts for close objects.
- [x] Start native brace once per episode and update world-space surface targets.
- [x] Port the authored OpenPhoria state/importance/ownership policy to GDScript.
- [x] Gate protection, get-up and freefall entry with ownership and support feedback.
- [x] Execute Godot policy/perception/dispatch tests and parse all project scripts.
- [x] Rebuild Android bridge and verify all required SDK exports resolve.

## Still missing / unverified

- [ ] Recover GTA IV's complete connected hazard sensor/decision/task subsystem.
- [ ] Establish complete original function boundaries, dependencies and provenance.
- [ ] Differentially validate recovered hazard functions against the original code.
- [ ] Replace provisional executable constants with a fully mapped original table.
- [ ] Migrate the retained hybrid SDK and its data schema to upstream v0.9.3.
- [ ] Route every reach/grab/locomotion operator exclusively through network ownership.
- [ ] Verify this project's physical reactions and rendering on Android hardware.
- [ ] Build and test matching Windows/Linux native libraries and release packages.

No percentage of Euphoria parity is claimed. Successful GDScript policy tests and
an Android ABI link check do not establish native physics or game parity.
