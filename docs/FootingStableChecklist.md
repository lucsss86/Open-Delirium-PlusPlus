# Native footing / V22 integration checkpoint

Source build: a6f17b31f8991989a49b3235c9e478b0bfe9f3d4. GitHub build 47867786667 passed Linux, Android ARM64, Windows and all three Godot bridge compilations; publication run 47869092452 succeeded.

## Implemented and checked

- [x] Instant same-agent support recovery; no fixed wait or contact re-arm timer.
- [x] Shared native support predicate for autonomous recovery and host-owned high-fall handoff.
- [x] DBM single-foot turning requests through existing lift, reach, probe and landing calculations.
- [x] Swing-foot yaw ownership; constrained feet and native reactions preempt whole-body turns.
- [x] PSAnimateStable arm-only adapter shared by physical aiming, manual reach/grab and NPC arm poses.
- [x] Native HeadAvoid math wired to a neck motor adapter; hazard gaze preserves balancer spine control.
- [x] Native object sensing, ArmBrace interception/contact-cushion path retained and regression tested.
- [x] Player Sandbox mouse look independent of held tool button; capture releases for UI/focus changes.
- [x] Unarmed FPS visual arms moved further forward; physics body unchanged.
- [x] V22 character, hybrid number profile and idle data byte-identical to tested SDK Arena data.
- [x] 3,246-frame BodyTurn regression and 1,080-frame footing scenario passed locally.
- [x] Footing scenario: 6.9/10.9 cm peak lift, 94 single-support frames, zero unsupported frames.
- [x] Support fixture: first eligible frame 0, recovery frame 1 (next native update), zero wait frames.
- [x] Godot native bridge, player freelook, hazard/animals and combat smoke tests passed on Linux.

## Still unverified or missing

- [ ] Exact original Morpheme turn-selection/gait reconstruction; stance request and yaw servo are authored.
- [ ] Full original support/recovery network equivalence; current eligibility thresholds are integration policy.
- [ ] Original full shield pose assets, full spine/root cushion feedback and entire HeadLook actuator parity.
- [ ] Full collision patch tracking/memory and curved hazard prediction.
- [ ] Broad slopes, stairs, moving platforms, unusual friction and all physical grab/turn combinations.
- [ ] Windows application execution and Android device execution/performance.
- [ ] Exported APK/EXE and new rendered footage for this milestone.
- [ ] Complete GTA IV / Morpheme Euphoria numerical and behavioural parity.

The Godot smoke harnesses report pre-existing resource/RID cleanup warnings at shutdown. They are not evidence of clean lifetime handling in the entire application. Original reference source remains private; no proprietary SDK source was committed.
