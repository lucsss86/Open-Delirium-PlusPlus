# PSAnimateStable

An optional **authored developer behaviour** for procedural physical animation in Open Delirium++ 0.9.3 no-game. It uses the existing muscular solver and the same physical body. It is not an original NaturalMotion behaviour or a claim of reconstructed game parity.

The native balancer and reaction tasks calculate their usual drives first. PSAnimateStable blends selected joint targets into a **copy of the outgoing muscle and constraint drives**. It never replaces the native character's internal targets, incoming animation, balance state, root transform, position or velocity. Collision, muscular strength and native joint/torque constraints still determine the resulting movement. Stopping removes the layer; no restoring animation or teleport is needed.

## Balance ownership

| Mode | Behaviour |
| --- | --- |
| `NM_PS_ADAPTIVE` (default) | While balancing, reserves legs and trunk. Other joints yield as lean, movement, spin or corrective stepping demand increases. Releases animation while fallen or without an active balancer. |
| `NM_PS_BALANCER_PRIORITY` | Reserves legs/trunk, caps remaining animation influence at 0.65, and releases it entirely during corrective stepping. Requires an active balancer. |
| `NM_PS_DEVELOPER` | Developer chooses each joint's weight and the balance share. A share of 1 reserves support joints; 0 permits full-body muscular animation. Does not start or stop the balancer. Can animate without a balancer or while airborne. |

“Stable” describes the default arbitration policy, not a guarantee that every animation survives every impact. Extreme arm motions can shift balance; full-body Developer control can cause falls. The native balancer remains free to step, stumble or fall. This layer adds no invisible root support force.

## Integration

Use `crates/delirium-sdk/include/open_delirium_behaviours.h`. Initialize the no-game SDK and character as usual, start native balance when desired, and then opt in:

```c
// Default adaptive policy. No muscles are driven until a target is supplied.
nm_agent_psanimate_configure(agent, NM_PS_ADAPTIVE, NULL, 0);
// Submit your game's current physical animation pose: 21 xyz/xyzw transforms.
nm_agent_psanimate_pose(agent, pose, 21);
```

Only relative rotations are extracted from pose input. Its root translation and all per-part translations are ignored. For procedural animation, `nm_agent_psanimate_angles` accepts three native joint-frame angles in radians per effector. Set `additive=1` for offsets from each newly calculated native balance/task target, or 0 for absolute targets. Unused hinge axes are ignored. Query `nm_agent_psanimate_joint_count` (currently 20) and `nm_agent_psanimate_joint_part` to map joints to the existing 21-part Fred layout. `nm_agent_psanimate_base_angles` reads unmodified native targets.

`nm_agent_psanimate_weights` supplies a 0..1 weight per effector. Native joint limits clamp targets, angular slew limits avoid abrupt requests, and weight blending handles start/stop. Full-body/leg animation requires Developer mode with an appropriate balance share. See the small C example in `crates/delirium-sdk/examples/psanimate_stable.c`.

The eight configuration floats are:

| Index | Setting | Default |
| --- | --- | --- |
| 0 | Overall weight | 1 |
| 1 | Stiffness; 0 inherits native stiffness | 12 |
| 2 | Damping ratio | 1 |
| 3 | Blend-in duration | 0.12 |
| 4 | Blend-out duration | 0.18 |
| 5 | Target speed limit, radians/s | 4 |
| 6 | Stale-input timeout; 0 holds a static target | 0.5 |
| 7 | Developer balance share | 1 |

Times and stiffness use standard-character units, consistent with native NM settings. Stream targets each game update, or explicitly choose timeout 0 for a persistent pose. Expired input fades out. `nm_agent_psanimate_stop(agent,0)` fades out; a nonzero second argument releases immediately on the next physics step. `nm_agent_psanimate_lock` lets another controller claim ownership.

The SDK's existing **LEAD** mode simulates the physical body normally. **FOLLOW** retains its existing external-physics contract: supply host body states, step the SDK, and apply `nm_agent_get_part_drives` forces/torques to the host bodies. Target submission does not teleport the bodies. The existing FOLLOW solver may predict internal poses during a step; it does not animate the external game automatically. This milestone provides an SDK API, not an already-wired Godot/Arena animation editor.

## Reactions and diagnostics

Native Shot/Grab/Brace/HighFall and SDK reaction ownership yield animation by default. Hazard-owned arms, removed parts and constrained parts are excluded. Death and explicit host locks always win. In Developer mode only, `nm_agent_psanimate_override_reactions` can opt into animation over the ordinary reaction layer; it does not remove those hard exclusions. Reserve this for deliberately authored game logic.

`nm_agent_psanimate_status` returns eight floats: enabled, mode, native balancer active, driven-joint count, maximum applied weight, balance demand, target age and reason bits. Reason bits: lock 1, reaction 2, stale 4, unsafe/no-balance stance 8, missing target 16, stopped 32. `nm_agent_psanimate_effective_weights` exposes the final weights per joint. Readbacks do not alter simulation state.

The CI regression runs the actual native solver: balanced procedural arm movement, all three policies, additive and absolute inputs, no teleport at target submission, stale-input release, native Shot/hazard ownership, Developer settings and FOLLOW force output. Rust tests check blend-rate consistency and configuration validation. Existing hazard, animal, balance and Recovery regressions continue to run. Live device gameplay and integration in a particular game's physics engine still need acceptance testing.
