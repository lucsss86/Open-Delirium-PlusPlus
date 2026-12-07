# BodyTurn — procedural physical turning

An optional authored controller for the native 0.9.3 no-game SDK. It turns a standing or moving Fred towards a world-space direction while leaving the existing balancer, foot contacts and muscular solver active. This is a new integration behaviour, not a reconstruction of an original NaturalMotion task.

## How it works

Whole-body mode combines rate-limited heading requests through native DBM pelvis control, coordinated native foot-yaw references, and hip/spine muscle requests. It also uses a bounded **yaw-only physical torque servo on the pelvis**. It adds no pitch/roll stabilization or positional support and never writes the body's transform, angular velocity or linear velocity. This actuator is authored: the default gains are mass-scaled (position gain 4, velocity gain 0.7, torque limit 1.5 per unit mass), rather than claimed as original GTA IV parameters.

The native balancer retains control of upright support and corrective stepping. Lean, movement and spin reduce turning influence. Falling, loss of balance, pinned support, native reactions and explicit ownership locks release the controller. Physical friction, impacts and joint limits can prevent exact heading convergence; “balance-aware” does not guarantee that arbitrary motions cannot fall.

Upper-body mode limits spine turning and uses the yaw servo to keep the pelvis near its starting heading. It distributes desired orientation along the spine through native joint conversion. It does not replace head-look or aiming controllers; those may look in another direction.

Hip turn deltas are composed with existing outgoing locomotion/animation drives. BodyTurn owns the spine while actively twisting, so PSAnimateStable exposes zero animation weight on those spine effectors during that interval. Arms and remaining procedural animation can continue. Shot, Grab, Brace, HighFall and an explicitly active native SpineTwist take precedence. Explicit BodyTurn headings override ordinary/random `bodyBalance.useBodyTurn` heading selection while enabled, without rewriting its parameters.

## API

Include `open_delirium_behaviours.h`. Start normal native balance, then enable the optional controller:

```c
nm_agent_bodyturn_configure(agent, NM_BODYTURN_WHOLE, NULL, 0);
float direction[3] = {-1, 0, 0}; // face left in the SDK's Z-up world
nm_agent_bodyturn_direction(agent, direction);
```

Stream direction requests before physics updates. The Z component is ignored, but a nonzero planar direction is required. `nm_agent_bodyturn_velocity` takes your existing locomotion's desired planar velocity and requests its heading; near-zero velocity leaves the previous target unchanged and does not refresh its expiry timer. Use explicit facing directions to strafe or walk backwards without turning towards movement.

**BodyTurn now requests single-foot stance correction through DBM. It does not generate a walking gait or turn-animation clips.** It supplies facing control for your existing animation/locomotion system. The movement regression uses the existing player controller and an external impulse; it does not establish a complete walking-animation system.

Mode `NM_BODYTURN_WHOLE` (0) turns the body with DBM support. `NM_BODYTURN_UPPER` (1) turns only the upper body within its configured limit and holds lower-body heading approximately. The current implementation requires the 21-part Fred layout and an active native balancer; animal rigs and airborne turning are outside this milestone. In FOLLOW mode, retain the existing host contract: feed body states and apply returned forces/torques in your game physics. The V22 sandbox integration is now included; see NativeFootingStable.md for the bridge and remaining validation limits.

Seven optional configuration floats:

| Index | Setting | Default |
| --- | --- | --- |
| 0 | Maximum requested yaw rate, rad/s | 0.6 |
| 1 | Requested angular acceleration, rad/s² | 1.2 |
| 2 | Overall importance | 1 |
| 3 | Upper-body target limit, radians | 0.5 |
| 4 | Spine stiffness | 12 |
| 5 | Spine damping ratio | 1.5 |
| 6 | Input timeout; 0 keeps a persistent target | 0.5 |

Settings use standard-character units. Rate/acceleration limit the controller's requests, not collision-induced body motion. Whole-body heading follows the shortest yaw arc. Upper-body mode may intentionally never close the pelvis-to-target error because its pelvis remains near the original heading.

`nm_agent_bodyturn_lock` yields to another owner. `nm_agent_bodyturn_stop` releases turning on the next physics update and rebases owned foot-yaw references; it does not restart balance or teleport into a rest pose. An ordinary `bodyBalance` heading controller resumes its own policy after release.

`nm_agent_bodyturn_status` returns eight floats: enabled, target yaw, measured pelvis yaw, pelvis heading error, requested angular rate, effective importance, balancer active and reason. Yaw is radians about +Z, with zero facing +Y. Reasons: 1 ownership lock, 2 native reaction/SpineTwist, 4 unsafe/no-balance/unsupported stance, 8 expired input, 16 missing target. Readbacks do not modify physics.

## Validation

The regression executes the actual compiled native solver: +90° and −45° standing turns, upper-body turning, desired-velocity steering during player-controller movement, input validation, expiry, owner locks, ShotTask priority, physical PSAnimateStable spine-animation coexistence and no transform teleport at target submission. The local run completed 3,246 physics steps with balance active throughout the requested turns. Platform-specific CI reports are published with each build; live game/device testing and broader surfaces, rigs and motion speeds remain unverified. Existing balance, Recovery, hazard, animal and PSAnimateStable regressions continue to run.

## Native footing update

The optional heading target now feeds a conservative stance-placement request to DBM. DBM retains ground probing, limb reach, foot lift, support transfer and landing calculations. Only the swinging foot receives an updated yaw reference. Pinned feet preempt whole-body steering. The stance target and trigger thresholds are authored; they are not represented as original Morpheme turn-selection logic. Flat-ground validation measured 6.9/10.9 cm maximum foot lift, 94 single-foot-support frames and zero frames with both feet unsupported during the 900-frame turn request. General terrain and moving platforms remain unverified.
