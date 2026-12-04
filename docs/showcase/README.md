# Native solver showcases

These are newly recorded outputs of the actual 0.9.3 hybrid SDK, rendered as
simple diagnostic capsules and boxes. They are not AI-generated illustrations,
Godot/Arena screenshots, GTA footage or hand-authored movement animations.
The renderer reads physical part positions and rotations from the SDK. It never
writes those transforms back to drive the character.

The mannequin is the inherited, authored no-game fixture embedded in the SDK.
No proprietary mesh, game binary or reference SDK is needed to reproduce these
clips. The crosshair is a supplied target point, **not a colliding prop**. These
SDK-level tests isolate the protection/math/ownership adapter; they do not test
the complete original environment perception or ImpactPredictor subsystem.

## 1. Native arm placement

![Native arm placement](placement.webp)

After two seconds of ordinary native balance, the host supplies a nearby target.
The ported ArmPlacement calculation produces importance-weighted arm requests;
Delirium's original IK and muscles consume them. The target is later cleared.
Green is arm-request importance, not a switch that moves the model directly.
This run measured about **6 cm of hand movement**, with peak importance **0.2734**.
It is a modest physical response, not a finished full-body protective shield.

## 2. Ownership and stale input

![Native network ownership](ownership.webp)

At 3.5 seconds an external task locks the network. Both protective arm-request
weights drop to zero while the same body keeps simulating. At 4.5 seconds the
lock is released, but the old hazard has expired. Protection resumes only after
a fresh hazard is supplied at 5.5 seconds. This isolates the ownership mechanism;
the lock represents another controller, not a rendered shot or grab animation.

## 3. Assisted support recovery

![Assisted support recovery](recovery.webp)

A real impulse produces the native fallen flag. At **3.25 seconds the test itself
places the same physical actor back in its saved upright pose**, with zero part
velocities, to represent an externally assisted pickup. The network then checks
support and reactivates native balance. The pose jump is explicit test setup.

This is **not an autonomous get-up**, a physical lifting tool, or an original
get-up animation. It demonstrates balance restoration on the existing actor
without destroying and respawning it. The character ends with pelvis height
about 0.924 m and native balancing active.

This reproduces a narrow regression fixture. It does not establish recovery
from arbitrary postures or all controller histories. An exploratory prolonged
floor-lift setup did not establish successful recovery in this session; broader
pickup cases remain an open limitation rather than a passing showcase.

## Measurements and reproduction

![Native trace measurements](measurements.png)

[results.json](results.json) contains the assertions and measured values.
[native-traces.json.gz](native-traces.json.gz) contains the full 60 Hz traces,
character description, SDK binary hash and source commit. The animations display
every sixth sample, at 10 frames per second. There is no pose interpolation.

```sh
# First prepare and compile the native SDK using ports/native093 on its branch.
python tools/showcase/collect.py /path/to/libdelirium_physics.so
python tools/showcase/render.py
```

Collection uses Python's standard library and ctypes. Rendering needs Pillow,
NumPy and Matplotlib. These are documentation tools, not runtime dependencies.
The local SDK was rebuilt from the complete source artifact for commit
`0bf6eba00465d6054e6df33d19ddcdbd1297bf95`. The CI Linux binary required a newer
glibc than this workspace; its source was reused, its binary was not silently
replaced by a different engine. All three recorded test assertions passed.
Android/Windows device execution and numerical parity with the original game
are not established by these renders.

The same collection and rendering pipeline also [passed in GitHub Actions](https://github.com/lucsss86/Open-Delirium-PlusPlus/actions/runs/47439271512). Its `open-delirium-native-showcases` artifact contains freshly generated renders and traces.
