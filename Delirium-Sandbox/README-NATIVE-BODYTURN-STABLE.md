# V23 native footing and stable arms update

Base: the supplied Delirium-V22-Graphics-Fred.zip (SHA256 5c878453284c722f10078e8088fba28bad17bf08d4a35b3b7fdc09d6be1d52cc).

The SDK owns support eligibility, instant recovery, turn stepping, hazard sensing, arm bracing and muscular animation arbitration. Godot supplies gameplay intent and renders the resulting body. No second physics body was added.

- BodyTurn now requests single-foot steps through DBM's ground probing, lift/reach/landing calculations. The stance foot retains its yaw reference. Whole-body turning releases for constrained feet, falling and native reactions.
- Native support recovery has no waiting timer. Contact manifolds, posture, intact legs/head and physical speed determine eligibility. A support/posture transition re-arms recovery. A failed balancer is not restarted every frame in the same support episode.
- Godot reads `support_status` to relinquish its own high-fall task; it does not independently decide posture/contact thresholds or wait for a confirmation timer. Ordinary SDK recovery stays on the same agent.
- Physical arm-only pose requests, aiming and manual reaching go through PSAnimateStable. Legs and balance remain native. Constrained limbs and native reactions retain priority.
- Physical player and NPC facing use SDK BodyTurn. The player can look within the head limit; movement or looking beyond that limit requests a body turn.
- Player Sandbox mouse motion rotates the view while using tools or holding a prop, without requiring the right mouse button. Clicking the player viewport captures the mouse; opening UI, changing modes or losing focus releases it. Editor/UI ownership remains separate.
- First-person unarmed viewmodel wrists are brought further forward to expose more forearm and upper arm. This is a visual overlay; impacts and collision use the actual native body.
- Hazard HeadAvoid separation/importance math is now connected to native neck muscles. Hazard gaze blends over voluntary gaze while a threat is active; the balancer keeps the spine. Source network look-ahead is 0.5 seconds and the HeadAvoid default safe radius is 0.5 metres.

## Authenticity and limits

Original-source numerical kernels and the new integration adapters are distinguished. Turn stance targeting, its trigger thresholds, the existing yaw servo, and the neck actuator mapping are authored integrations. They are not a claim that Morpheme's entire runtime has been reconstructed. Source references were read from the privately supplied EuphoriaRuntime archive; that proprietary source is not redistributed here. Full shield poses/root feedback, original collision patch memory, every controller and numerical parity with GTA IV remain incomplete.

Turn tests establish lifted feet, single-foot support and maintained balance on the flat test floor. They do not establish realistic stepping on every terrain, staircase, moving platform or friction setting. Android and Windows binaries must match the new native ABI; do not mix this bridge with an older SDK.

## Build and test

Obtain `full-native093-source.tar.gz` from [the tested CI artifacts](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47867786667) (also included under `sdk/` in the full project package). Extract it into a new `sdk-source` directory. Build native SDK there with `cargo build --locked -p delirium-sdk --features hybrid --release`. Copy the resulting shared library to the platform's `bin` directory and rebuild the corresponding bridge. Linux bridge supports `CC=cc`.

Godot bridge test:
`godot --headless --path . --script res://tests/native_bodyturn_stable.gd`

Native tests and measured results are included under `native093/footing-stable/`.
