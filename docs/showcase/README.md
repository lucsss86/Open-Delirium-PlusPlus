# Native Fred showcase suite

Eight actual Delirium Sandbox captures with native Open Delirium++ 0.9.3 physics, blue Fred, no HUD. The suite checks each scenario before publishing. These are visual regression scenarios, not numerical GTA IV parity tests.

| Capture | Setup and check |
| --- | --- |
| balance | Light torso impulse; displacement check |
| heavy-push | Strong torso impulse; displacement check |
| object-brace | Moving kinematic block sent through the sandbox's native obstacle bridge; nearby contact and displacement |
| catch-fall | Physical push plus explicit native CatchFall activation; hand contact check |
| stair-roll | 48 wide, small steps, native RollDownStairs activation and initial impulse; descent and contact checks |
| floating-ball | Floating ball driven toward Fred from several directions via the native obstacle bridge; nearby contact and displacement |
| pistol | Actual sandbox pistol weapon selection, ray hit and health change |
| flip-landing | Distributed launch impulses, no landing pose reset; rotation, upright foot contact, rapid balance restoration and sustained balance checks |

Moving props are externally driven test fixtures, not autonomous motion. Contact-near counts are proximity plus native part contact, not per-object manifold attribution. The flip is a controlled launch demonstration, not proof of arbitrary flip recovery. See [validation.txt](validation.txt) for actual metrics.

- [Successful render and publish run](https://github.com/lucsss86/Delirium-Sandbox/actions/runs/48193994884)
- [Capture source](https://github.com/lucsss86/Delirium-Sandbox/blob/d2bd0b43c470b517bf2a518016f0e602a5dd3cc8/tests/sdk_showcase.gd)
- [Source media commit](https://github.com/lucsss86/Delirium-Sandbox/commit/d2bd0b43c470b517bf2a518016f0e602a5dd3cc8)

To reproduce from the sandbox checkout, import with Godot 4.7.2, then run the capture scene with `SHOWCASE_RECORD=1`, optionally `SHOWCASE_CASE=flip-landing`, and `DELIRIUM_SHOWCASE_OUT` set to a frame directory. Use `godot --path . --fixed-fps 30 --audio-driver Dummy res://tests/sdk_showcase.tscn -- --studio-direct`. The README WebP loops are encoded from the recorded viewport frames at 15 FPS.
