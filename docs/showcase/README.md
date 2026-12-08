# Native Fred tests — Delirium Sandbox

These animated WebP loops are direct captures from the actual [Delirium Sandbox](https://github.com/lucsss86/Delirium-Sandbox) Godot project, not Blender visualizations. The capture uses the native 0.9.3 SDK (core 903), the Fred skin, its neutral #5C78C4 material on body and eyes, and the Empty stage. The 3D viewport is recorded directly, with no HUD or interface. No replacement solver or pose animation is introduced by the capture script.

| Loop | Scenario |
| --- | --- |
| balance.webp | Standing Fred receives a physical impulse |
| object-brace.webp | A moving heavy block approaches Fred; this is a contact scenario, not proof of a specific brace handler |
| shot.webp | Native shot reaction requested through the sandbox runtime |

Each test records 90 frames at 30 FPS (3 seconds, 640×360 source). The README loops are encoded at 480×270 and 15 FPS. These are visual regression examples, not proof of GTA IV numerical parity.

- [Capture source](https://github.com/lucsss86/Delirium-Sandbox/blob/3b191cf7de9534de330bd785f3b5ddc1d12dcca2/tests/sdk_showcase.gd)
- [Successful GitHub render and publish run](https://github.com/lucsss86/Delirium-Sandbox/actions/runs/48191021463)
- [Validation log](validation.txt)
- [Source media commit](https://github.com/lucsss86/Delirium-Sandbox/commit/3b191cf7de9534de330bd785f3b5ddc1d12dcca2)

To reproduce in the sandbox checkout, import the project with Godot 4.7.2 and run `godot --path . --fixed-fps 30 --audio-driver Dummy res://tests/sdk_showcase.tscn -- --studio-direct`. Set `DELIRIUM_SHOWCASE_OUT` to choose the frame output directory. A graphical display or Xvfb is required. Earlier Blender-based recordings and traces are retained in Git history, not in the current showcase directory.
