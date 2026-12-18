# DeliriumNetwork – native layer bindings, stage 1

This is a **source preview**, not a full Phoenix evaluator port or new native
SDK binary. Phoenix Alpha14's layered graph is the intended architecture; this
first increment exposes existing native behavior lanes so the graph can drive
them without replacing the native state machine, muscles, or solver. No code
or assets from the proprietary compiled Morpheme network are included.

## ABI

`nm_agent_network_layers(agent, values, len)` takes a validated row-major
float table, 5 states × 7 lanes, range 0..1. A NULL pointer and zero length
restores the original policy. Invalid values leave the previous table intact.
Only a 21-part native humanoid is supported.

Rows: Idle, Disturbed, Airborne, Fallen, Get-up (native status values 0–4).
Columns: hazard attention, left arm placement, right arm placement,
left brace, right brace, shield, balance recovery. Recovery is an enable gate;
all other weights scale their physical outputs. These are native behavior
lanes, not arbitrary message IDs. The all-one default preserves previous
behavior; no aiming/waving is introduced. The native task/animation/death lock,
balance budget, contact checks, and recovery latch still take precedence.
Profiles belong to an agent instance; if the host replaces that agent, apply
the profile to the replacement.

The C Godot bridge dynamically detects the optional SDK export so old SDKs
continue to work. The separate Rust Godot extension exposes
`network_layers_support()`, `network_enable(enabled)` and
`network_layers(PackedFloat32Array)` with the optional `network-layers` feature.
Runtime operations require a hybrid SDK and previously initialized ragdoll.

## Testing

After provisioning Rust and dependencies, run:
```sh
cargo test -p delirium-sdk --features hybrid layer_weights
cargo build --release -p delirium-sdk --features hybrid
```

Also run the existing native hazard/support/ownership integration suite and
rebuild each target-specific SDK & bridge. The Linux C bridge can be compiled
separately and queried for compatibility, but a bridge with the old SDK is
not proof the new native layer table works.

## Remaining work

Full PHX graph import/evaluation, user-defined state transitions, compositing
of every native behavior (including shot, windmill, grab/ledge, weak brace,
locomotion, fall and full get-up), persistent behavior lifetimes and runtime
parity testing are not part of this initial binding milestone. The native
legacy pathways for those behaviors remain unchanged. No public release of
new platform binaries should be made until the corresponding SDK builds and
physical integration tests pass.
