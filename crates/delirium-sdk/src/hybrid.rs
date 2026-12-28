//! Godot compatibility API for the actual upstream 0.9.3 SDK.
use crate::*;
mod protection;
mod program;
mod layer_weights;
use layer_weights::*;
use protection::*;
use delirium::hazard as hz;
mod animals;
mod psanimate;
mod appendages;
mod bodyturn;
#[unsafe(no_mangle)] pub extern "C" fn nm_core_version()->i32{903}
#[unsafe(no_mangle)] pub extern "C" fn nm_number_schema()->i32{1107}
#[unsafe(no_mangle)] pub extern "C" fn nm_numbers_are_provisional()->i32{delirium_data::kv::own() as i32}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_unlock_own(profile:*const c_char)->i32{
    match delirium_data::kv::unlock_own(unsafe{text(profile)}){
        Ok(missing)=>missing.len() as i32,Err(e)=>fail(NM_E_PARSE,format!("nm_unlock_own: {e}"))}
}
fn release_weak(a:&mut NmAgent){
    if a.more.network.weak_owned{
        a.agent.release_network_brace();a.more.network.weak_owned=false;a.more.network.weak_missing=0.0;
        // Restore only the balance option borrowed by the weak-brace actuator.
        let mut config=a.agent.network_balance_config();config.step_clamp_scale=a.more.network.weak_steps;a.agent.configure_balance(config);a.agent.msgs.configure_balance.step_clamp_scale=config.step_clamp_scale;
    }
}
/// Public no-game fork's authored fixture. The host may instead load its own
/// private Fred profile using the original nm_init_character entrypoint.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_own_character(buf:*mut c_char,len:i32)->i32{
    unsafe{put(include_str!("homer-own.json"),buf,len)}
}

#[derive(Clone,Copy)]
struct HazardGaze {id:i32,point:Vec3,centre:Vec3,velocity:Vec3,still:f32,missing:f32,weight:f32}
#[derive(Default)]
pub(crate) struct NativeNetwork {
    sensor:NativeSensors,enabled:bool,auto_hazard:bool,brace_enabled:bool,weak_brace:bool,weak_owned:bool,weak_missing:f32,weak_steps:f32,brace_doing:[bool;2],hazard_status:[f32;8],external_lock:bool,hazard:Option<(i32,[f32;14])>,age:f32,
    arms:[PlacementState;2],head_avoid:HeadAvoid,hazard_state:HazardState,shield:ShieldManagement,
    stable:f32,down:f32,pose_owned:bool,wall_cooldown:f32,wall_latch:Option<(i32,[f32;14],f32)>,gaze_track:Option<HazardGaze>,foot_gaze_weight:f32,attention_output:Option<nm::ProtectionHead>,turn_saved:Option<(bool,Vec3,i32,[f32;6])>,
    restore_latched:bool,was_balancing:bool,arm_targets:[Option<nm::ProtectionTarget>;2],arm_weights:[f32;2],
    pose_before:Vec<Transform>,pose_written:Vec<Transform>,follow_before:Vec<(String,f32)>,follow_written:Vec<(String,f32)>,
    shield_pose:Vec<Transform>,status:[f32;12],layer_weights:LayerWeights,smoothed_layers:Option<[f32;LANES]>,windmill_owned:bool,program:program::Program,social_mask:u8,
}

/// Status: state, support, left/right placement, shield upper/lower, hazard
/// level, time to impact, get-up request, shield-pose-missing, external/native
/// ownership lock, shield yaw. States 0 idle,1 disturbed,2 airborne,3 fallen,4 get-up.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_status(a:*const NmAgent,out:*mut f32,len:i32)->i32{
    let a=agent_ref!(a);if out.is_null()||len<12{return fail(NM_E_ARG,"network status requires 12 floats")}
    unsafe{std::ptr::copy_nonoverlapping(a.more.network.status.as_ptr(),out,12)};12
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_enable(a:*mut NmAgent,on:i32)->i32{
    let a=agent!(a);if a.build.parts.len()!=21{return fail(NM_E_STATE,"native network currently requires the Fred 21-part layout")}
    if on==0{release_pose(a);release_weak(a);release_windmill(a);}
    a.more.network.enabled=on!=0;
    // The authored automatic dodge is never part of this network.
    a.more.xr&=!NM_XR_DODGE;
    if on==0{a.agent.set_protection_targets([None;2]);a.more.network.hazard=None;a.more.network.gaze_track=None;a.more.network.attention_output=None;a.agent.set_protection_head(None)}
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_lock(a:*mut NmAgent,locked:i32)->i32{
    let a=agent!(a);if locked!=0{release_pose(a);release_weak(a);release_windmill(a);}
    a.more.network.external_lock=locked!=0;
    if locked!=0{a.agent.set_protection_targets([None;2])}0
}
/// Optional authored layer weights: 5 states x 9 lanes, row-major; accepts legacy 35 floats.
/// NULL/0 restores the original policy. Reject invalid input without changing
/// the actor. The actual native state and lock rules remain authoritative.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_layers(a:*mut NmAgent,values:*const f32,len:i32)->i32{
    let a=agent!(a);
    if a.build.parts.len()!=21{return fail(NM_E_STATE,"network layers require a 21-part native body")}
    if values.is_null() && len==0 {a.more.network.layer_weights=LayerWeights::default();return 0}
    if values.is_null()||(len!=SIZE as i32&&len!=35){return fail(NM_E_ARG,"network layers requires 45 or 35 floats or NULL/0")}
    let Some(weights)=LayerWeights::parse(unsafe{std::slice::from_raw_parts(values,len as usize)}) else {
        return fail(NM_E_ARG,"network layer weights must be finite in [0,1]")
    };
    a.more.network.layer_weights=weights;0
}

/// Read the current state's authored weight; -1 means invalid actor/lane.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_lane_weight(a:*const NmAgent,lane:i32)->f32{
    let Some(a)=(unsafe{a.as_ref()}) else{return -1.0};
    if lane<0||lane>=LANES as i32{return -1.0}
    if !a.more.network.enabled{return 1.0}
    a.more.network.layer_weights.state(a.more.network.status[0] as usize)[lane as usize]
}
/// Native grip constraints, left bit 0, right bit 1. Not guessed from proximity.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_grip_mask(a:*const NmAgent)->i32{
    let a=agent_ref!(a);let mut mask=0;
    for grip in &a.agent.doll.grips{if grip.0==16{mask|=1}if grip.0==20{mask|=2}}
    mask
}
pub(crate) fn owns_network(a:&NmAgent)->bool{a.more.network.enabled}
pub(crate) fn social_allowed(a:&NmAgent)->bool {
    autonomous_fall_allowed(a) && a.more.network.brace_enabled
        && {let w=a.more.network.layer_weights.state(a.more.network.status[0] as usize);w[LEDGE].max(w[BRACE_LEFT]).max(w[BRACE_RIGHT])>0.0}
}
pub(crate) fn social_risk(a:&NmAgent)->bool {
    let n=&a.more.network;
    !a.agent.balancing() || a.agent.fallen || n.status[6]>0.12
        || a.agent.doll.com().1.length_squared()>1.44 || a.agent.doll.vel(0).1.length_squared()>2.25
}
pub(crate) fn autonomous_fall_allowed(a:&NmAgent)->bool {
    owns_network(a)&&a.build.parts.len()==21&&!a.more.network.external_lock&&!a.dead
        &&a.mode!=NM_MODE_FOLLOW&&a.shot.is_none()&&a.blast.is_none()&&a.fire.is_none()
        &&a.tackle.is_none()&&a.fall.is_none()&&a.shock<=0.0&&a.more.pose.is_none()
        &&a.more.script.is_none()&&a.more.sit.is_none()&&a.more.learned.is_none()
        &&a.more.walk.is_none()&&a.more.jump.is_none()&&(a.more.xs.autonomous_hold||(a.grab.is_none()&&a.more.leash.is_empty()))
}

pub(crate) fn ledge_allowed(a:&NmAgent)->bool{!owns_network(a)||a.more.network.layer_weights.state(a.more.network.status[0] as usize)[LEDGE]>0.0}
fn release_windmill(a:&mut NmAgent){
    if a.more.network.windmill_owned {a.agent.stop_arms_windmill();a.more.network.windmill_owned=false;}
}
/// Z-up, world space: target[3], outward normal[3], point velocity[3], mass,
/// impact time, active danger, passive importance, unbraceable-hazards flag.
/// Geometry/perception is supplied by the host; this is not a port of the full
/// original ImpactPredictor collision-query subsystem.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_hazard(a:*mut NmAgent,id:i32,packet:*const f32,len:i32)->i32{
    let a=agent!(a);
    if packet.is_null(){a.more.network.hazard=None;return 0}
    if len!=14{return fail(NM_E_ARG,"network hazard requires 14 floats")}
    let p=unsafe{std::slice::from_raw_parts(packet,14)};
    if !p.iter().all(|f|f.is_finite())||p[9]<0.0||p[10]<0.0||!(0.0..=1.0).contains(&p[11])||!(0.0..=1.0).contains(&p[12]){
        return fail(NM_E_ARG,"invalid network hazard")
    }
    let mut p:[f32;14]=p.try_into().unwrap();
    for x in &mut p[0..3]{*x/=a.u.len()}
    for x in &mut p[6..9]{*x/=a.u.len()/a.u.time()}
    p[9]/=a.u.mass();p[10]/=a.u.time();
    a.more.network.hazard=Some((id,p));a.more.network.age=0.0;0
}
/// Select native perception and object bracing. Existing manual hazard packets
/// remain available when this behaviour is disabled. Disabling does not stop
/// balancing or other network layers. No automatic dodge is enabled.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_hazard_awareness(a:*mut NmAgent,on:i32,object_bracing:i32)->i32{
    if on!=0{let code=unsafe{nm_agent_network_enable(a,1)};if code!=0{return code}}
    let a=agent!(a);
    if a.more.network.auto_hazard==(on!=0) && a.more.network.brace_enabled==(object_bracing!=0) && a.more.network.weak_brace==(object_bracing==2){return 0}
    release_weak(a);a.more.network.auto_hazard=on!=0;
    a.more.network.brace_enabled=object_bracing!=0;a.more.network.weak_brace=object_bracing==2;a.more.network.brace_doing=[false;2];
    a.more.network.hazard_status=[0.0;8];a.more.network.sensor=NativeSensors::default();a.more.network.gaze_track=None;a.agent.set_protection_head(None);a.agent.set_protection_targets([None;2]);0
}
/// Native diagnostics: enabled, selected shape ID, impact time, urgency,
/// multiple unbraceable impacts, left/right phase (0 off,1 intercept,2 cushion),
/// hazard-free time. No GTA/RDR2 binary is consulted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_hazard_status(a:*const NmAgent,out:*mut f32,len:i32)->i32{
    let a=agent_ref!(a);if out.is_null()||len<8{return fail(NM_E_ARG,"hazard status requires 8 floats")}
    unsafe{std::ptr::copy_nonoverlapping(a.more.network.hazard_status.as_ptr(),out,8)};8
}

/// Optional explicit shield pose, in the native 21-part transform format.
/// It must come from the intended pose asset or be deliberately authored by
/// the caller. The SDK never fabricates a Morpheme ShieldPose from NMBrace.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_shield_pose(a:*mut NmAgent,pose:*const f32,parts:i32)->i32{
    let a=agent!(a);
    if pose.is_null(){a.more.network.shield_pose.clear();return 0}
    if parts!=21{return fail(NM_E_ARG,"shield pose needs 21 native transforms")}
    let v=unsafe{std::slice::from_raw_parts(pose,147)};
    if !v.iter().all(|x|x.is_finite()){return fail(NM_E_ARG,"nonfinite shield pose")}
    let mut f=Vec::new();
    for row in v.chunks_exact(7){
        let q=Quat::from_xyzw(row[3],row[4],row[5],row[6]);
        if q.length_squared()<1e-8{return fail(NM_E_ARG,"invalid shield quaternion")}
        f.push(Transform::from_translation(Vec3::from_slice(&row[..3])/a.u.len()).with_rotation(q.normalize()));
    }
    let root=f[0];
    for t in &mut f{t.translation=root.rotation.inverse()*(t.translation-root.translation);t.rotation=root.rotation.inverse()*t.rotation}
    a.more.network.shield_pose=f;0
}

// Release only the pose and follows that still match this owner's writes.
// A foreign controller's incoming pose or changed weights are left untouched.
fn release_pose(a:&mut NmAgent){ release_pose_native(&mut a.agent,&mut a.more.network); }
fn release_pose_native(agent:&mut Agent,n:&mut NativeNetwork){
    if !n.pose_owned{return}
    if agent.incoming==n.pose_written{
        agent.incoming=std::mem::take(&mut n.pose_before);
        for written in &n.follow_written{
            if agent.follow.iter().any(|f|f==written){
                agent.follow.retain(|f|f!=written);
                if let Some(old)=n.follow_before.iter().find(|f|f.0==written.0){agent.follow.push(old.clone());}
            }
        }
    }
    n.pose_owned=false;n.pose_written.clear();n.follow_written.clear();n.follow_before.clear();n.pose_before.clear();
}

// One native predicate shared by autonomous recovery and host-owned task handoff.
fn recovery_eligible(a:&NmAgent,frames:&[Transform],up:Vec3,velocity:Vec3,spin:f32)->bool {
    recovery_eligible_native(&a.agent,a.dead,frames,up,velocity,spin)
}
fn recovery_eligible_native(agent:&Agent,dead:bool,frames:&[Transform],up:Vec3,velocity:Vec3,spin:f32)->bool {
    let pelvis=frames[0].translation;
    let foot_ok=|k:usize|{let p=frames[k].translation;
        agent.doll.recovery_foot_contact(k,p)&&pelvis.z-p.z>0.28&&(pelvis-p).with_z(0.0).length()<0.78};
    !dead&&(foot_ok(3)||foot_ok(6))&&up.z>0.58
        &&agent.doll.gone&((1u32<<1)|(1u32<<2)|(1u32<<4)|(1u32<<5)|(1u32<<12))==0
        &&velocity.with_z(0.0).length()<4.5&&velocity.z.abs()<7.5&&spin<5.0
}
/// eligible, native foot mask, torso up, pelvis/lowest-foot height, COM speed,
/// angular speed, balancing, fallen. Read-only; no elapsed-time condition.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_support_status(a:*const NmAgent,out:*mut f32,len:i32)->i32 {
    let a=agent_ref!(a);if out.is_null()||len<8{return fail(NM_E_ARG,"support status requires 8 floats")}
    let frames:Vec<_>=a.agent.doll.frames().collect();if frames.len()!=21{return fail(NM_E_STATE,"support requires Fred layout")}
    let up=(frames[12].translation-frames[0].translation).normalize_or(Vec3::Z);
    let (_,vel)=a.agent.doll.com();let spin=a.agent.doll.vel(0).1.length();
    let mask=(a.agent.doll.recovery_foot_contact(3,frames[3].translation) as u8)
        |((a.agent.doll.recovery_foot_contact(6,frames[6].translation) as u8)<<1);
    let values=[recovery_eligible(a,&frames,up,vel,spin) as u8 as f32,mask as f32,up.z,
        frames[0].translation.z-frames[3].translation.z.min(frames[6].translation.z),vel.length(),spin,
        a.agent.balancing() as u8 as f32,a.agent.fallen as u8 as f32];
    unsafe{std::ptr::copy_nonoverlapping(values.as_ptr(),out,8)};8
}

pub(crate) fn network_step(a:&mut NmAgent,w:&NmWorld,dt:f32){
    psanimate::gate(a);
    release_pose(a);
    let mut net=std::mem::take(&mut a.more.network);
    net.social_mask=a.more.social.mask();
    let lock=net.external_lock||a.dead||a.mode==NM_MODE_FOLLOW||a.shot.is_some()||a.blast.is_some()||a.fire.is_some()
        ||a.tackle.is_some()||a.fall.is_some()||a.shock>0.0||a.more.pose.is_some()||a.more.script.is_some()
        ||a.more.sit.is_some()||a.more.learned.is_some()||a.more.walk.is_some()
        ||a.more.jump.is_some()||false;
    with_tp(|tp| network_native(&mut a.agent,&a.build,&w.0,&w.1,tp,&mut net,lock,a.dead,true,dt));
    // Existing ArmsWindmillAdaptive actuator, but scheduled deterministically by
    // physics, not a random fall trigger. Never take the arms from a protection,
    // grab, shot, high-fall or foreign behavior; never wave in settled idle.
    let state=net.status[0] as usize;
    net.status[10]=lock as u8 as f32;
    // Authored programs must yield to the same native ownership rules as protection.
    if lock || a.grab.is_some() || !a.more.leash.is_empty() {
        net.program.yield_ownership();
    } else {
        net.program.step(&mut a.agent,&a.build,&w.0,state,net.enabled);
    }
    let weight=net.smoothed_layers.unwrap_or_else(||net.layer_weights.state(state))[WINDMILL];
    let spin=a.agent.doll.vel(0).1.length();
    let velocity=a.agent.doll.com().1;
    let risk=(spin/3.0).max((-velocity.z/3.0).max(0.0)).max(velocity.with_z(0.0).length()/4.0).clamp(0.0,1.0);
    // Autonomous network owns windmill scheduling; legacy XR flags remain for non-network hosts.
    let active=net.enabled&&!lock&&!a.dead&&!net.external_lock&&!net.program.contains("armsWindmillAdaptive")&&state==2&&risk>(if net.windmill_owned {0.12} else {0.20})&&weight>0.0
        &&net.status[6]<0.25&&net.arm_weights.iter().all(|x|*x<0.12)&&!net.weak_owned
        &&a.agent.doll.grips.is_empty()&&a.more.social.mask()==0&&!a.more.xs.autonomous_hold&&!a.more.xs.survival_tuck;
    if active {
        if !a.agent.arms_windmill_active(){
            let mut w=nm::ArmsWindmill::default();
            w.amplitude*=weight*(0.45+0.55*risk);w.period=(1.15-0.5*risk).clamp(0.65,1.15);
            w.phase=std::f32::consts::PI;w.disable_on_impact=true;
            a.agent.arms_windmill(w);net.windmill_owned=true;
        }
    }else if net.windmill_owned{a.agent.stop_arms_windmill();net.windmill_owned=false;}
    a.more.network=net;
}

/// Native Rust host adapter; the SDK C ABI and Playroom share the same policy.
#[derive(Default)]
pub struct RoomNetwork { inner: NativeNetwork }
impl RoomNetwork {
    pub fn reset(&mut self) { self.inner=NativeNetwork::default(); }
    pub fn step(&mut self,agent:&mut Agent,build:&Build,world:&Collision,obstacles:&[Obstacle],tp:&TaskParams,
        locked:bool,dead:bool,hazards:bool,recovery:bool,dt:f32) {
        self.inner.enabled=hazards||recovery;self.inner.auto_hazard=hazards;self.inner.brace_enabled=hazards;
        release_pose_native(agent,&mut self.inner);
        let lock=locked||dead||agent.protection_native_task_busy();
        network_native(agent,build,world,obstacles,tp,&mut self.inner,lock,dead,recovery,dt);
    }
    /// Set a compiled state/layer table, or restore defaults with an empty slice.
    pub fn set_layer_weights(&mut self,weights:&[f32])->bool {
        if weights.is_empty(){self.inner.layer_weights=LayerWeights::default();return true}
        if let Some(value)=LayerWeights::parse(weights){self.inner.layer_weights=value;true}else{false}
    }
    pub fn status(&self)->[f32;12]{self.inner.status}
}
fn network_native(agent:&mut Agent,build:&Build,world:&Collision,obstacles:&[Obstacle],tp:&TaskParams,
    net:&mut NativeNetwork,lock:bool,dead:bool,recovery_enabled:bool,dt:f32) {
    net.status=[0.0;12];net.age+=dt;
    net.wall_cooldown=(net.wall_cooldown-dt).max(0.0);
    agent.set_protection_targets([None;2]);agent.set_protection_head(None);
    let frames:Vec<_>=agent.doll.frames().collect();
    if frames.len()!=21{return}
    let up=(frames[12].translation-frames[0].translation).normalize_or(Vec3::Z);
    let right=(frames[18].translation-frames[14].translation).normalize_or(Vec3::X);
    let forward=up.cross(right).normalize_or(Vec3::Y);
    let feet=[3usize,6].into_iter().any(|k|agent.doll.recovery_foot_contact(k,frames[k].translation));
    let supported=feet&&up.z>0.72&&frames[0].translation.z-frames[3].translation.z.min(frames[6].translation.z)>0.32;
    let (_,velocity)=agent.doll.com();
    let spin=agent.doll.vel(0).1.length();
    net.stable=if supported&&velocity.length()<0.8{net.stable+dt}else{0.0};
    let body=agent.doll.collided(&[0,1,2,4,5,7,8,9,10,11,12,13,14,15,16,17,18,19,20]);
    net.down=if !supported&&body&&velocity.length()<0.85&&spin<1.0{net.down+dt}else{0.0};
    net.status[0]=if supported{if net.stable>=0.2{0.0}else{1.0}}else if !feet&&!body{2.0}else if net.down>=0.35{4.0}else{3.0};
    net.status[1]=supported as u8 as f32;net.status[8]=(net.status[0]==4.0) as u8 as f32;
    if !net.enabled||lock{
        net.status[10]=lock as u8 as f32;
        net.hazard=None;net.age=0.0;
        net.smoothed_layers=None;
        // Restore borrowed configuration without restarting or stopping a foreign task.
        if let Some((enabled,pos,index,p))=net.turn_saved.take(){
            let cfg=&mut agent.msgs.body_balance;
            if cfg.use_body_turn && cfg.turn2_target_prob==1.0 && cfg.turn_off_prob==0.0 {
                cfg.use_body_turn=enabled;cfg.head_look_pos=pos;cfg.head_look_instance_index=index;
                cfg.turn_off_prob=p[0];cfg.turn2_target_prob=p[1];cfg.turn2_vel_prob=p[2];
                cfg.turn_away_prob=p[3];cfg.turn_left_prob=p[4];cfg.turn_right_prob=p[5];
            }
        }
        if net.weak_owned{agent.release_network_brace();net.weak_owned=false;net.weak_missing=0.0;let mut c=agent.network_balance_config();c.step_clamp_scale=net.weak_steps;agent.configure_balance(c);agent.msgs.configure_balance.step_clamp_scale=c.step_clamp_scale;}
        // Do not issue stop messages or remove another owner's follows.
        net.hazard_status=[net.auto_hazard as u8 as f32,-1.0,0.0,0.0,0.0,0.0,0.0,net.hazard_state.free_time];
        net.sensor=NativeSensors::default();net.wall_latch=None;net.gaze_track=None;net.foot_gaze_weight=0.0;net.attention_output=None;
        net.arm_targets=[None;2];net.arm_weights=[0.0;2];
        net.was_balancing=agent.balancing()&&!agent.fallen;
        return;
    }
    // Continuous neighbouring-state membership for non-exclusive lanes.
    // Authored zero gates and recovery/ledge ownership remain authoritative.
    let state=net.status[0] as usize;
    let mut requested=net.layer_weights.state(state);
    let neighbour=match state {0=>1,1=>if !feet {2}else{0},2=>1,3=>4,_=>3};
    let mix=match state {
        0=>((1.0-up.z)*2.0).clamp(0.0,0.45),
        1=>if !feet {0.45}else{((up.z-0.65)*1.2).clamp(0.0,0.45)},
        2=>if feet {0.45}else{0.0},
        3=>(net.down/0.35).clamp(0.0,0.45),
        _=>0.0,
    };
    let adjacent=net.layer_weights.state(neighbour);
    for i in 0..LANES {
        if requested[i]>0.0 && i!=RECOVERY && i!=LEDGE {
            requested[i]+=(adjacent[i]-requested[i])*mix;
        }
    }
    let layers=layer_weights::transition(net.smoothed_layers.unwrap_or(requested),requested,dt);
    net.smoothed_layers=Some(layers);
    // Instant same-body catch: genuine native foot contact near walkable ground.
    // Distinguish a new landing/raised stance from a DBM failure on the same
    // support episode. Never repeatedly restart a balancer that chose to fall.
    let pelvis=frames[0].translation;
    let recovery_support=recovery_eligible_native(agent,dead,&frames,up,velocity,spin);
    let balancing_now=agent.balancing()&&!agent.fallen;
    if balancing_now && net.stable>=0.2 {net.restore_latched=false;}
    // Rearm on a physical episode transition, never elapsed time.
    // Low posture or real loss of both foot manifolds opens a new catch.
    if !feet || up.z<0.42 || pelvis.z-frames[3].translation.z.min(frames[6].translation.z)<0.22 {
        net.restore_latched=false;
    }
    if layers[RECOVERY]>0.0&&recovery_enabled&&recovery_support&&(!agent.balancing()||agent.fallen)&&!net.restore_latched {
        net.restore_latched=true;
        agent.body_balance_stop();agent.fallen=false;
        nm::task_balance(agent,build,world,tp,"*",None,false);
    }
    net.was_balancing=balancing_now || (agent.balancing()&&!agent.fallen);
    // Balance gets priority continuously, not as an on/off shield switch.
    let stepping=agent.balance_steps().is_some_and(|(_,n)|n!=0);
    let lean=((0.93-up.z)/0.40).clamp(0.0,1.0);
    let motion=(velocity.with_z(0.0).length()/3.0).clamp(0.0,1.0);
    let turn=(spin/5.0).clamp(0.0,1.0);
    let demand=(lean*0.72+motion*0.24+turn*0.20+if stepping{0.30}else{0.0}).clamp(0.0,1.0);
    let budget=if agent.balancing(){1.0-demand}else{1.0};
    net.hazard_status=[net.auto_hazard as u8 as f32,-1.0,0.0,0.0,0.0,0.0,0.0,net.hazard_state.free_time];
    let chest=(frames[14].translation+frames[18].translation)*0.5;
    let auto=if net.auto_hazard {sense_hazard(agent,world,obstacles,&frames,chest,velocity,feet,&mut net.sensor,dt)}else{None};
    let manual=net.hazard.filter(|_|net.age<0.25);
    let mut hazard=match (auto,manual){(Some(a),Some(b))=>Some(if b.1[10]<a.1[10]{b}else{a}),(a,b)=>a.or(b)};
    // The generic sphere sweep may choose a floor edge/triangle seam. Find
    // the actual vertical face independently, using its geometric normal.
    // This is the same native collision mesh, not a Godot ray/pose override.
    if net.auto_hazard && net.brace_enabled && velocity.with_z(0.0).length()>0.30 {
        let end=chest+velocity*0.25;
        let tris=world.tris_near(chest.min(end)-Vec3::splat(1.0),chest.max(end)+Vec3::splat(1.0));
        let wall=tris.iter().filter_map(|tri|{
            let [a,b,c]=tri.0;
            let raw=(b-a).cross(c-a).normalize_or_zero();
            if raw.length_squared()<0.5 || raw.z.abs()>0.40{return None}
            let n=if (chest-a).dot(raw)<0.0{-raw}else{raw};
            let gap=(chest-a).dot(n);let closing=-velocity.dot(n);
            if gap<0.03||gap>0.82||closing<0.30{return None}
            let time=((gap-0.36)/closing).max(0.0);
            if time>0.22{return None}
            let predicted=chest+velocity*time;
            let point=predicted-n*(predicted-a).dot(n);
            let inside=|p:Vec3,q:Vec3|(q-p).cross(point-p).dot(raw)>= -0.025*(q-p).length();
            if !inside(a,b)||!inside(b,c)||!inside(c,a){return None}
            Some((time,(i32::MIN,[point.x,point.y,point.z,n.x,n.y,n.z,0.0,0.0,0.0,1e10,time,0.95,1.0,0.0])))
        }).min_by(|a,b|a.0.total_cmp(&b.0));
        if let Some((time,packet))=wall {
            if hazard.is_none_or(|(id,p)|id==i32::MIN||p[10]>=time) {hazard=Some(packet);}
        }
    }
    // Distinguish a stationary wall plane from a moving prop. Box adapters
    // can report infinite effective mass even for host-driven moving objects.
    let is_wall=|id:i32,p:&[f32;14]| {
        let normal=Vec3::from_slice(&p[3..6]);
        let stationary=Vec3::from_slice(&p[6..9]).length_squared()<0.04;
        let plane=id<0 || obstacles.iter().find(|o|o.id==id).is_some_and(|o|
            o.half.z>=0.5 && o.half.x.max(o.half.y)>=0.55 && o.vel.length_squared()<0.04 && o.spin.length_squared()<0.04);
        net.brace_enabled && stationary && plane && p[9]>=1e9 && normal.z.abs()<0.45
    };
    if let Some((id,p))=hazard {
        let normal=Vec3::from_slice(&p[3..6]).normalize_or_zero();
        let closing=(-velocity.dot(normal)).max(0.0);
        if is_wall(id,&p) && p[10]<0.22 && closing>0.30 && p[11]>0.05 {
            net.wall_latch=Some((id,p,0.28));
        }
    }
    let mut instant_wall=false;
    if let Some((id,mut p,left))=net.wall_latch {
        let normal=Vec3::from_slice(&p[3..6]).normalize_or_zero();
        let target=Vec3::from_slice(&p[0..3]);
        let gap=(chest-target).dot(normal);
        let wall_still_exists=id==i32::MIN||obstacles.iter().any(|o|o.id==id);
        if left>0.0 && wall_still_exists && is_wall(id,&p) && gap.abs()<0.78
            && hazard.is_none_or(|(other,_)|other==id) {
            let point=chest-normal*gap;
            p[0..3].copy_from_slice(&point.to_array());
            p[10]=0.0;p[11]=p[11].max(0.75);p[12]=1.0;
            hazard=Some((id,p));instant_wall=true;
            net.wall_latch=Some((id,p,left-dt));
        }else{net.wall_latch=None;}
    }
    // Turn-to-Brace borrows only the native balance turning parameters.
    // Parameter-only messages preserve the running balance episode.
    let turn_target=hazard.filter(|(_,p)|agent.balancing()&&net.brace_enabled&&p[11]>0.2&&p[10]<0.7&&p[13]==0.0)
        .map(|(_,p)|Vec3::from_slice(&p[0..3]))
        .filter(|p|{
            // Estimate remaining reach and yaw from the current physical pose.
            // Do not turn the root simply because a hazard is behind it.
            let direction=(*p-chest).with_z(0.0).normalize_or_zero();
            let torso_right=(frames[18].translation-frames[14].translation).with_z(0.0).normalize_or_zero();
            let torso_forward=Vec3::Z.cross(torso_right).normalize_or(forward);
            let head_forward=(frames[12].rotation*Vec3::Y).with_z(0.0).normalize_or(torso_forward);
            let yaw=|a:Vec3,b:Vec3|a.dot(b).clamp(-1.0,1.0).acos();
            let torso_used=yaw(forward,torso_forward);
            let torso_need=yaw(torso_forward,direction);
            let head_used=yaw(torso_forward,head_forward);
            let head_need=yaw(head_forward,direction);
            let arms_limited=[14usize,18].into_iter().all(|k|{
                let reach=frames[k].translation.distance(frames[k+1].translation)+frames[k+1].translation.distance(frames[k+2].translation);
                agent.doll.gone&(1<<(k+2))!=0 || agent.doll.part_constrained(k+2) ||
                frames[k].translation.distance(*p)>reach*0.92 ||
                torso_forward.dot((*p-frames[k].translation).with_z(0.0).normalize_or_zero())< -0.25
            });
            let torso_limit=torso_used>0.45 && torso_need>0.40;
            let head_limit=head_used>0.65 && head_need>0.30;
            let torso_requests_more=torso_used>0.55 && torso_need>0.65 &&
                torso_forward.cross(direction).z*forward.cross(torso_forward).z>0.0;
            (torso_limit && head_limit && arms_limited) || torso_requests_more
        });
    use delirium::msg::Value::{Bool as TB,Float as TF,Vec3 as TV,Int as TI};
    if let Some(target)=turn_target {
        let p=&agent.msgs.body_balance;
        if net.turn_saved.is_none(){net.turn_saved=Some((p.use_body_turn,p.head_look_pos,p.head_look_instance_index,
            [p.turn_off_prob,p.turn2_target_prob,p.turn2_vel_prob,p.turn_away_prob,p.turn_left_prob,p.turn_right_prob]));}
        nm::send_task_msgs(agent,build,world,&[("bodyBalance",vec![("useBodyTurn",TB(true)),("headLookPos",TV(target)),
            ("headLookInstanceIndex",TI(-1)),("turnOffProb",TF(0.0)),("turn2TargetProb",TF(1.0)),
            ("turn2VelProb",TF(0.0)),("turnAwayProb",TF(0.0)),("turnLeftProb",TF(0.0)),("turnRightProb",TF(0.0))])]);
    } else if let Some((enabled,pos,index,p))=net.turn_saved.take(){
        if agent.balancing(){
            nm::send_task_msgs(agent,build,world,&[("bodyBalance",vec![("useBodyTurn",TB(enabled)),("headLookPos",TV(pos)),
                ("headLookInstanceIndex",TI(index)),("turnOffProb",TF(p[0])),("turn2TargetProb",TF(p[1])),
                ("turn2VelProb",TF(p[2])),("turnAwayProb",TF(p[3])),("turnLeftProb",TF(p[4])),("turnRightProb",TF(p[5]))])]);
        }
    }
    // Attention is a separate owner from arm protection. Retain the same
    // moving obstacle between prediction misses, even during balance stepping.
    if let Some((id,p))=hazard {
        let point=Vec3::from_slice(&p[0..3]);
        let centre=obstacles.iter().find(|o|o.id==id).map_or(point,|o|o.at);
        if p[11].max(p[12])>0.05 && net.gaze_track.is_none_or(|g|g.id!=id) {
            net.gaze_track=Some(HazardGaze{id,point,centre,velocity:Vec3::from_slice(&p[6..9]),still:0.0,missing:0.0,weight:0.0});
        }
    }
    let mut attention:Option<nm::ProtectionHead>=None;
    if let Some(mut g)=net.gaze_track {
        let packet=hazard.filter(|(id,_)|*id==g.id).map(|(_,p)|p);
        let mut moving=false;
        if let Some(o)=obstacles.iter().find(|o|o.id==g.id) {
            let point=hz::nearest_on_box(o,chest);
            let v=o.vel+o.spin.cross(point-o.com);
            moving=v.length()>0.075 || o.at.distance(g.centre)>0.002;
            g.point=point;g.centre=o.at;g.velocity=v;g.missing=0.0;
        } else if let Some(p)=packet {
            let point=Vec3::from_slice(&p[0..3]);
            let v=Vec3::from_slice(&p[6..9]);
            moving=v.length()>0.075 || point.distance(g.point)>0.012;
            g.point=point;g.centre=point;g.velocity=v;g.missing=0.0;
        } else {
            g.missing+=dt;g.velocity=Vec3::ZERO;
        }
        g.still=if moving{0.0}else{g.still+dt};
        let distance=chest.distance(g.point);
        let spatial=(1.0-(distance-0.65).max(0.0)/1.55).clamp(0.0,1.0);
        let temporal=(1.0-(g.still-0.65).max(0.0)/1.35).clamp(0.0,1.0);
        let present=(1.0-(g.missing-0.15).max(0.0)/0.65).clamp(0.0,1.0);
        let want=spatial*temporal*present;
        let rate=if want>g.weight{14.0}else{4.0};
        g.weight+=(want-g.weight)*(1.0-(-rate*dt).exp());
        if g.weight>0.008 || want>0.0 {
            let (shift,avoid)=if let Some(p)=packet {
                let normal=Vec3::from_slice(&p[3..6]).normalize_or(-forward);
                head_avoid(&mut net.head_avoid,frames[12].translation,g.point,normal,p[12].max(p[11]),0.5,dt)
            } else {(Vec3::ZERO,0.0)};
            attention=Some(nm::ProtectionHead{gaze:g.point+g.velocity*0.12,velocity:g.velocity,
                shift,look_weight:g.weight*layers[ATTENTION],avoid_weight:avoid*budget*layers[ATTENTION]});
            net.gaze_track=Some(g);
        }else if g.missing>0.8 || distance>2.2 {net.gaze_track=None;}
        else {net.gaze_track=Some(g);}
    }
    // Balance and falling attention do not require a legacy impact-look flag.
    // A tracked hazard retains priority; otherwise look toward useful footing.
    let imminent_hazard=hazard.is_some_and(|(_,p)|p[10]<0.35&&p[11].max(p[12])>0.35);
    let footing_urgent=(!feet&&velocity.z < -0.65)||(agent.balancing()&&demand>0.65);
    let use_footing=!imminent_hazard&&(footing_urgent||net.gaze_track.is_none());
    if use_footing && layers[ATTENTION]>0.0 {
        let horizontal=velocity.with_z(0.0);
        let direction=horizontal.normalize_or(forward.with_z(0.0).normalize_or(Vec3::Y));
        let falling=!feet && velocity.z < -0.65;
        let searching=agent.balancing() && (stepping || demand>0.25);
        let want=if falling{0.85}else if searching{(0.25+demand*0.55).min(0.8)}else{0.0};
        net.foot_gaze_weight+=(want-net.foot_gaze_weight)*(1.0-(-6.0*dt).exp());
        if net.foot_gaze_weight>0.015 {
            let origin=pelvis+direction*(0.45+horizontal.length().min(3.0)*0.25);
            let target=world.cast(origin,-Vec3::Z,8.0).map_or(origin-Vec3::Z*1.2,|(t,_)|origin-Vec3::Z*t);
            attention=Some(nm::ProtectionHead{gaze:target,velocity:Vec3::ZERO,
                shift:Vec3::ZERO,look_weight:net.foot_gaze_weight*layers[ATTENTION],avoid_weight:0.0});
        }
    } else {net.foot_gaze_weight*=(-10.0*dt.max(0.0)).exp();}
    // Crossfade attention targets and release toward native gaze on loss.
    let alpha=1.0-(-12.0*dt.max(0.0)).exp();
    net.attention_output=match (net.attention_output,attention) {
        (Some(prev),Some(mut next))=>{
            next.gaze=prev.gaze.lerp(next.gaze,alpha);
            next.velocity=prev.velocity.lerp(next.velocity,alpha);
            next.shift=prev.shift.lerp(next.shift,alpha);
            next.look_weight=prev.look_weight+(next.look_weight-prev.look_weight)*alpha;
            next.avoid_weight=prev.avoid_weight+(next.avoid_weight-prev.avoid_weight)*alpha;
            Some(next)
        },
        (Some(mut prev),None)=>{
            prev.look_weight*=(-6.0*dt.max(0.0)).exp();
            prev.avoid_weight*=(-12.0*dt.max(0.0)).exp();
            (prev.look_weight.max(prev.avoid_weight)>0.008).then_some(prev)
        },
        (None,next)=>next,
    };
    if layers[ATTENTION]==0.0 {net.attention_output=None;}
    agent.set_protection_head(net.attention_output);
    // The optional actuator is the original WEAK brace controller, selected
    // only after this network's real hazard perception and ownership checks.
    // Airborne and tilted characters use independent protective arm placement,
    // rather than the upright-only WEAK actuator swallowing their hazard.
    if net.weak_brace && !instant_wall && !agent.fallen && up.z>0.58 && feet && net.social_mask==0 {
        let live=hazard.filter(|(_,p)|net.brace_enabled&&layers[BRACE_LEFT].max(layers[BRACE_RIGHT])>0.0&&p[11]>0.05&&p[13]==0.0&&p[10]<0.70);
        if let Some((id,p))=live.filter(|_|!agent.fallen&&up.z>0.58){
            if !net.weak_owned{
                net.weak_steps=agent.network_balance_config().step_clamp_scale;
                agent.msgs.configure_balance=agent.network_balance_config();
                let set=delirium::brace::Set::read(tp,"WEAK");
                let mut messages=delirium::brace::start(&set,&mut RAND.lock().unwrap_or_else(|e|e.into_inner()),false);
                // Keep the existing DBM. WEAK's 0.4 step clamp prevents normal
                // recovery steps, and its grabbing can pull the torso over.
                messages.retain(|(name,_)|*name!="stayUpright"&&*name!="configureBalance");
                nm::send_task_msgs(agent,build,world,&messages);
                net.weak_owned=true;
            }
            let surface=Vec3::from_slice(&p[..3]);
            let obstacle=obstacles.iter().find(|o|o.id==id);
            let surface=obstacle.map_or(surface,|o|hz::nearest_on_box(o,chest));
            let (target,index)=obstacle.map_or((surface,-1),|o|(o.rot.inverse()*(surface-o.at),id));
            let closing=((Vec3::from_slice(&p[6..9])-velocity).dot(Vec3::from_slice(&p[3..6]).normalize_or(-forward))).max(0.0);
            let urgency=p[11].clamp(0.0,1.0);
            let imminence=(1.0-p[10]/0.70).clamp(0.0,1.0);
            let mass_ratio=(p[9]/agent.doll.mass().max(0.001)).clamp(0.0,1.0);
            let impact_priority=(closing/4.0).clamp(0.0,1.0)*(0.35+0.65*mass_ratio);
            let intensity=urgency.max(impact_priority).max(imminence*urgency.sqrt())*layers[BRACE_LEFT].max(layers[BRACE_RIGHT]).clamp(0.0,1.0);
            use delirium::msg::Value::{Vec3 as V,Float as F,Int as I,Bool as B};
            nm::send_task_msgs(agent,build,world,&[
                ("braceForImpact",vec![("pos",V(target)),("look",V(target)),("instanceIndex",I(index)),
                    ("grabStrength",F(0.0)),("grabDistance",F(0.0)),("grabHoldTimer",F(0.0)),("grabDontLetGo",B(false)),("braceDistance",F(1.05+0.35*intensity)),("bodyStiffness",F(4.0+10.0*intensity)),("legStiffness",F(6.0+8.0*intensity))]),
                ("configureBalance",vec![("stepClampScale",F(1.0))])]);
            net.weak_missing=0.0;net.status[6]=p[11];net.status[7]=p[10];
            net.hazard_status=[net.auto_hazard as u8 as f32,id as f32,p[10],p[11],p[13],4.0,4.0,0.0];
        }else if net.weak_owned{
            net.weak_missing+=dt;
            if net.weak_missing<0.18&&!agent.fallen {
                let gain=(1.0-net.weak_missing/0.18).clamp(0.0,1.0);
                nm::send_task_msgs(agent,build,world,&[("braceForImpact",vec![("bodyStiffness",Value::Float(3.0+9.0*gain)),("legStiffness",Value::Float(6.0+6.0*gain))])]);
            }
            if net.weak_missing>=0.18||agent.fallen{
                agent.release_network_brace();net.weak_owned=false;net.weak_missing=0.0;
                use delirium::msg::Value::Float as F;
                nm::send_task_msgs(agent,build,world,&[("configureBalance",vec![("stepClampScale",F(net.weak_steps))])]);
            }
        }
        // Keep arm output and release smoothing active during brief hazard loss.
    }
    if net.weak_owned && (!net.weak_brace || instant_wall || agent.fallen || up.z<=0.58 || !feet || net.social_mask!=0){agent.release_network_brace();net.weak_owned=false;let mut c=agent.network_balance_config();c.step_clamp_scale=net.weak_steps;agent.configure_balance(c);agent.msgs.configure_balance.step_clamp_scale=c.step_clamp_scale;}
    let mut targets=[None;2];
    let mut shield_importance=0.0;let mut shield_direction=Vec3::ZERO;
    if let Some((id,p))=hazard{
        let target=Vec3::from_slice(&p[0..3]);let normal=Vec3::from_slice(&p[3..6]).normalize_or(-forward);
        let object_velocity=Vec3::from_slice(&p[6..9]);
        // instant_wall is latched above only for a stationary wall plane.
        let chest=(frames[14].translation+frames[18].translation)*0.5;
        let previous_free=net.hazard_state.free_time;
        let output=hazard_response(&mut net.hazard_state,HazardInput{
            id,impact:target,centre:target,velocity:object_velocity,point_velocity:object_velocity,
            protect_velocity:velocity,body_velocity:velocity,normal,mass:p[9],body_mass:agent.doll.mass(),
            time:p[10],danger:p[11],impact_speed:(object_velocity-velocity).length(),angular_speed:spin,
            chest,up,not_braceable:p[13]!=0.0},dt);
        if net.auto_hazard{net.hazard_state.free_time=if output.hazardousness>0.75{0.0}else{previous_free+dt};}
        net.hazard_status[1]=id as f32;net.hazard_status[2]=p[10];net.hazard_status[3]=p[11];net.hazard_status[4]=p[13];
        net.status[6]=output.hazardousness;net.status[7]=output.time_to_impact;
        shield_importance=output.shield;shield_direction=output.direction;
        {
            for side in 0..2{
                let (shoulder,elbow,hand)=if side==0{(14,15,16)}else{(18,19,20)};
                let shoulder_pos=frames[shoulder].translation;
                let length=shoulder_pos.distance(frames[elbow].translation)+frames[elbow].translation.distance(frames[hand].translation);
                // Original brace-style independent wall contact requests. Project
                // each shoulder to the actual surface, not a shared point clamped
                // back toward the body. Delirium IK handles the reachable length.
                if instant_wall && layers[BRACE_LEFT+side]>0.0 && agent.doll.gone&(1<<hand)==0 && !agent.doll.part_constrained(hand) {
                    let base=shoulder_pos+Vec3::Z*(-0.045);
                    let place=base-normal*(base-target).dot(normal);
                    let surface=obstacles.iter().find(|o|o.id==id).map_or(place,|o|hz::nearest_on_box(o,place));
                    let gap=(shoulder_pos-surface).dot(normal);
                    if gap> -0.12 && shoulder_pos.distance(surface)<length+0.22 {
                        let pos=surface+normal*0.035;
                        // Proportional wall support: closing speed and balance demand
                        // determine urgency; a stationary palm need not push hard.
                        let closing=(-velocity.dot(normal)).max(0.0);
                        let urgency=(closing/3.0).clamp(0.0,1.0);
                        let support=(1.0-budget).clamp(0.0,1.0);
                        let intensity=urgency.max(support*0.65);
                        targets[side]=Some(nm::ProtectionTarget{position:pos,normal,velocity:Vec3::ZERO,
                            importance:0.25+0.75*intensity,stiffness:6.0+6.0*intensity,damping_ratio:1.0,wall:true,brace:true,reach_hint:surface});
                        net.hazard_status[5+side]=3.0;
                    }
                    continue;
                }
                // Connected original ArmBrace geometry adjustment, intercept and
                // contact-cushion request. Delirium retains root/balance ownership.
                if layers[BRACE_LEFT+side]>0.0&&net.auto_hazard&&net.brace_enabled&&p[11]>0.0&&output.shield<1.0 && !agent.doll.hazard_contact(12,id) && !agent.doll.grips.iter().any(|g|g.0==hand) {
                    if let Some(place)=hz::arm_place(&mut net.brace_doing[side],target,normal,shoulder_pos,chest,agent.doll.com().0,right,chest,up,forward){
                        let obstacle=obstacles.iter().find(|o|o.id==id);
                        let point=obstacle.map_or(place,|o|hz::nearest_on_box(o,place));
                        let hand_pos=frames[hand].translation;
                        let contact=agent.doll.hazard_contact(hand,id);
                        let mass=[shoulder,elbow,hand].into_iter().map(|k|agent.doll.part_mass(k)).sum::<f32>()*0.5;
                        let mut dynamic=hz::BraceDynamic::new(agent.doll.mass()*0.5,mass.max(0.001),p[9].max(0.001),
                            chest,hand_pos,point,velocity,agent.doll.vel(hand).0,object_velocity,length);
                        dynamic.max_reach=length;
                        if let Some(control)=hz::brace_control(dynamic,chest,velocity,hand_pos,point,object_velocity,shoulder_pos,p[11],contact,1.0){
                            net.hazard_status[5+side]=if control.cushion{2.0}else{1.0};
                            targets[side]=Some(nm::ProtectionTarget{position:control.position,normal,velocity:control.velocity,
                                importance:control.importance,stiffness:control.stiffness,damping_ratio:control.damping_ratio,wall:false,brace:true,reach_hint:target});
                            continue;
                        }
                    }
                }
                let o=placement(&mut net.arms[side],PlacementInput{
                    target,normal,target_velocity:object_velocity,importance:p[12],shoulder:shoulder_pos,chest,forward,up,right,
                    hand:frames[hand].translation,hand_velocity:agent.doll.vel(hand).0,
                    palm_normal:frames[hand].rotation*Vec3::Y,reach_base:shoulder_pos,length,max_extension:if net.auto_hazard{1.0}else{0.82},normal_drive:1.0,constrained:false});
                // Keep compact protection even for a distant predicted impact or
                // a full shield request without the original shield pose asset.
                let fallback=(output.shield>0.0 || (p[11]>0.10&&o.importance<0.05))&&net.shield_pose.is_empty();
                if fallback{
                    let toward=(target-chest).normalize_or(forward);
                    let flat=(toward-up*toward.dot(up)).normalize_or(forward);
                    let side_sign=if side==0{-1.0}else{1.0};
                    let height=(toward.dot(up)*0.22+0.10).clamp(-0.20,0.27);
                    let guard=chest+flat*0.27+up*height+right*side_sign*0.12;
                    let pos=shoulder_pos+(guard-shoulder_pos).clamp_length_max(length*0.78);
                    targets[side]=Some(nm::ProtectionTarget{position:pos,normal,velocity:Vec3::ZERO,importance:p[12].max(output.shield*0.78).clamp(0.0,1.0),stiffness:0.0,damping_ratio:1.0,wall:false,brace:p[11]>0.10 || (p[12]>0.12&&object_velocity.length()>0.10&&target.distance(chest)<0.85),reach_hint:target});
                }else if output.shield<1.0&&o.importance>0.0{
                    targets[side]=Some(nm::ProtectionTarget{position:o.position,normal:o.normal,velocity:o.velocity,importance:o.importance,stiffness:0.0,damping_ratio:1.0,wall:false,brace:p[11]>0.05 || (p[12]>0.12&&object_velocity.length()>0.10&&target.distance(chest)<0.85),reach_hint:target});
                }
            }
        }
    }
    // Allocate brace effort independently: prefer the nearer available arm
    // for lateral low-energy threats, preserve bilateral emergency protection.
    if let Some((id,p))=hazard {
        let point=Vec3::from_slice(&p[0..3]);
        let normal=Vec3::from_slice(&p[3..6]).normalize_or(-forward);
        let closing=((Vec3::from_slice(&p[6..9])-velocity).dot(normal)).max(0.0);
        let severity=p[11].clamp(0.0,1.0).max((closing/4.0).clamp(0.0,1.0));
        let mut score=[0.0f32;2];
        for side in 0..2 {
            let (shoulder,elbow,hand)=if side==0{(14,15,16)}else{(18,19,20)};
            if agent.doll.gone&(1<<hand)!=0 || agent.doll.part_constrained(hand) || agent.doll.grips.iter().any(|g|g.0==hand) {
                targets[side]=None;net.arm_targets[side]=None;net.arm_weights[side]=0.0;continue;
            }
            if let Some(t)=targets[side].filter(|t|t.brace||t.wall) {
                let length=frames[shoulder].translation.distance(frames[elbow].translation)+frames[elbow].translation.distance(frames[hand].translation);
                let reach=(1.0-frames[shoulder].translation.distance(t.position)/(length.max(0.01)*1.4)).clamp(0.0,1.0);
                let near=(1.0-frames[shoulder].translation.distance(point)/1.5).clamp(0.0,1.0);
                score[side]=(0.2+0.5*reach+0.3*near)*layers[BRACE_LEFT+side];
                if agent.doll.hazard_contact(hand,id){score[side]+=0.5;}
            }
        }
        if score[0]>0.0&&score[1]>0.0 {
            let preferred=if score[0]>=score[1]{0}else{1};
            let other=1-preferred;
            let contrast=((score[preferred]-score[other])/score[preferred].max(0.01)).clamp(0.0,1.0);
            let secondary=1.0-contrast*(1.0-severity)*0.9;
            if let Some(t)=targets[other].as_mut(){t.importance*=secondary;}
        }
    }
    // One bounded outward contact impulse. Only push when a palm has reached
    // the same wall plane and the solver reports real contact.
    if instant_wall && net.wall_cooldown<=0.0 {
        if let Some((id,p))=hazard {
            let target=Vec3::from_slice(&p[0..3]);
            let normal=Vec3::from_slice(&p[3..6]).normalize_or_zero();
            let closing=(-velocity.dot(normal)).max(0.0);
            let palms:Vec<usize>=[16usize,20].into_iter().filter(|&k|
                layers[if k==16{BRACE_LEFT}else{BRACE_RIGHT}]>0.0 && agent.doll.hazard_contact(k,id) && !agent.doll.part_constrained(k)
                && (frames[k].translation-target).dot(normal).abs()<0.12).collect();
            if !palms.is_empty() && closing>0.15 && budget>0.45 {
                // A genuine palm contact may already have stopped COM motion;
                // give one small release push, scaled up only for a moving body.
                let impulse=normal*(agent.doll.mass()*(closing*0.22).clamp(0.0,0.28)/palms.len() as f32);
                for k in palms {
                    agent.doll.impulse(k,frames[k].translation,impulse*layers[if k==16{BRACE_LEFT}else{BRACE_RIGHT}]);
                    net.hazard_status[if k==16{5}else{6}]=4.0;
                }
                net.wall_cooldown=0.32;net.wall_latch=None;
            }
        }
    }
    // Smooth each physical arm independently; give corrective stepping a
    // quick release and let a persistent threat raise the arms again afterward.
    for side in 0..2{
        let lane=targets[side].or(net.arm_targets[side]).map_or(PLACE_LEFT+side,|t|if t.brace||t.wall{BRACE_LEFT+side}else{PLACE_LEFT+side});
        let authored=layers[lane];
        if authored==0.0{targets[side]=None;net.arm_targets[side]=None;net.arm_weights[side]=0.0;net.status[2+side]=0.0;continue}
        if net.social_mask&(1<<side)!=0 {net.arm_targets[side]=None;net.arm_weights[side]=0.0;targets[side]=None;continue;}
        let hand=if side==0{16}else{20};
        let free=agent.doll.gone&(1<<hand)==0&&!agent.doll.part_constrained(hand)&&!agent.doll.grips.iter().any(|g|g.0==hand);
        if !free{net.arm_targets[side]=None;net.arm_weights[side]=0.0;targets[side]=None;net.status[2+side]=0.0;continue;}
        // Retain the current protective arm request while WEAK owns the
        // reaction; a lost intercept or step budget must not drop the arms.
        let sustained=net.weak_owned&&net.weak_missing<0.18;
        if sustained&&targets[side].is_none(){targets[side]=net.arm_targets[side].filter(|t|t.brace&&!t.wall);}
        let desired=targets[side].map_or(0.0,|t|t.importance)*budget.max(if sustained{0.70}else{0.0})*authored;
        let desired=if sustained&&targets[side].is_some_and(|t|t.brace){desired.max(net.arm_weights[side]*0.995).min(authored)}else{desired};
        if let Some(mut t)=targets[side]{
            if let Some(prev)=net.arm_targets[side] {
                // Smooth the request itself, not just its activation weight.
                // Fast interception remains responsive; ordinary reaches stay compliant.
                let response=if instant_wall {28.0} else if t.brace {20.0} else {9.0};
                let alpha=1.0-(-response*dt.max(0.0)).exp();
                t.position=prev.position.lerp(t.position,alpha);
                t.velocity=prev.velocity.lerp(t.velocity,alpha);
                t.normal=prev.normal.lerp(t.normal,alpha).normalize_or(t.normal);
                t.reach_hint=prev.reach_hint.lerp(t.reach_hint,alpha);
                t.stiffness=prev.stiffness+(t.stiffness-prev.stiffness)*alpha;
                t.damping_ratio=prev.damping_ratio+(t.damping_ratio-prev.damping_ratio)*alpha;
            }
            net.arm_targets[side]=Some(t);
        }
        let rate=if !sustained&&demand>0.50&&desired<net.arm_weights[side]{18.0}else if desired>net.arm_weights[side]{13.0}else{5.0};
        net.arm_weights[side]+=(desired-net.arm_weights[side])*(1.0-(-rate*dt.max(0.0)).exp());
        targets[side]=net.arm_targets[side].filter(|_|net.arm_weights[side]>0.015).map(|mut t|{t.importance=net.arm_weights[side];t});
        net.status[2+side]=targets[side].map_or(0.0,|t|t.importance);
        if targets[side].is_none(){net.arm_targets[side]=None;}
    }
    let mut shield=shield_management(&mut net.shield,shield_direction,shield_importance,supported,forward,right,up,1.0,dt);
    if instant_wall || net.social_mask!=0 {shield.upper=0.0;shield.lower=0.0;}
    shield.upper*=budget*layers[SHIELD];shield.lower*=if agent.balancing(){0.0}else{budget*layers[SHIELD]};
    net.status[4]=shield.upper;net.status[5]=shield.lower;net.status[11]=shield.yaw;
    if shield.upper>0.0{
        if net.shield_pose.len()==21{
            net.pose_before=agent.incoming.clone();
            net.follow_before=agent.follow.iter().filter(|f|["ua","un","us","lb"].contains(&f.0.as_str())).cloned().collect();
            let root=frames[0];agent.incoming=net.shield_pose.iter().map(|t|Transform{
                translation:root.translation+root.rotation*t.translation,rotation:root.rotation*t.rotation,scale:Vec3::ONE}).collect();
            for (mask,weight) in [("ua",shield.upper),("un",shield.upper),("us",shield.lower),("lb",shield.lower)]{
                agent.follow.retain(|f|f.0!=mask);if weight>0.0{agent.follow.push((mask.into(),weight))}
            }
            net.follow_written=agent.follow.iter().filter(|f|["ua","un","us","lb"].contains(&f.0.as_str())).cloned().collect();
            net.pose_written=agent.incoming.clone();net.pose_owned=true;
        }else{net.status[9]=1.0} // Explicit unmet pose input, never a brace substitute.
    }
    if hazard.is_none(){net.hazard_state.free_time+=dt;}
    net.hazard_status[7]=net.hazard_state.free_time;
    agent.set_protection_targets(targets);
}

/// BraceDynamic diagnostic: masses[3], length, base/hand/hazard positions[9],
/// velocities[9], brace direction[3], intercept velocity[3]. Five outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_protection_brace_math(input:*const f32,len:i32,out:*mut f32,capacity:i32)->i32{
    if input.is_null()||out.is_null()||len!=28||capacity<5{return fail(NM_E_ARG,"brace math: 28 in / 5 out")}
    let p=unsafe{std::slice::from_raw_parts(input,28)};
    if !p.iter().all(|f|f.is_finite())||p[..4].iter().any(|&f|f<=0.0){return fail(NM_E_ARG,"invalid brace inputs")}
    let v=|i|Vec3::from_slice(&p[i..i+3]);
    let d=hz::BraceDynamic::new(p[0],p[1],p[2],v(4),v(7),v(10),v(13),v(16),v(19),p[3]);
    let values=[d.distance_scale(),d.stiffness_scale(),d.control_mass(),d.impact_mass(),d.intercept_time(v(22),v(25))];
    unsafe{std::ptr::copy_nonoverlapping(values.as_ptr(),out,5)};5
}

/// Diagnostic math entrypoint used by original-source differential tests.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_protection_placement_math(input:*const f32,len:i32,out:*mut f32,capacity:i32)->i32{
    if input.is_null()||out.is_null()||len!=42||capacity<15{return fail(NM_E_ARG,"placement math: 42 in / 15 out")}
    let p=unsafe{std::slice::from_raw_parts(input,42)};
    if !p.iter().all(|f|f.is_finite())||p[36]<=0.0||p[37]<0.0{return fail(NM_E_ARG,"invalid placement inputs")}
    let v=|i|Vec3::from_slice(&p[i..i+3]);let mut s=PlacementState{in_range:p[40]!=0.0};
    let o=placement(&mut s,PlacementInput{target:v(0),normal:v(3),target_velocity:v(6),shoulder:v(9),chest:v(12),forward:v(15),up:v(18),right:v(21),hand:v(24),hand_velocity:v(27),palm_normal:v(30),reach_base:v(33),length:p[36],max_extension:p[37],importance:p[38],constrained:p[39]!=0.0,normal_drive:p[41]});
    let f=[o.position.x,o.position.y,o.position.z,o.normal.x,o.normal.y,o.normal.z,o.velocity.x,o.velocity.y,o.velocity.z,o.importance,o.normal_weight,o.wrist_reduction,o.gravity,o.drive_compensation,s.in_range as u8 as f32];
    unsafe{std::ptr::copy_nonoverlapping(f.as_ptr(),out,15)};15
}

/// Diagnostic original HeadAvoid update calculation (no pose/force writes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_protection_head_math(input:*const f32,len:i32,out:*mut f32,capacity:i32)->i32{
    if input.is_null()||out.is_null()||len!=13||capacity<4{return fail(NM_E_ARG,"head math: 13 in / 4 out")}
    let p=unsafe{std::slice::from_raw_parts(input,13)};
    if !p.iter().all(|x|x.is_finite())||p[10]<=0.0||p[11]<0.0{return fail(NM_E_ARG,"invalid head inputs")}
    let v=|i|Vec3::from_slice(&p[i..i+3]);let mut s=HeadAvoid{importance:p[12]};
    let (shift,importance)=head_avoid(&mut s,v(0),v(3),v(6),p[9],p[10],p[11]);
    let values=[shift.x,shift.y,shift.z,importance];unsafe{std::ptr::copy_nonoverlapping(values.as_ptr(),out,4)};4
}

// Native world bridge. Original ImpactPredictor uses PhysX environment patches;
// this adapter uses Delirium triangle sweeps and known oriented obstacle boxes.
// Constant linear velocity only; no claim of full patch/acceleration parity.
#[derive(Default)]
struct NativeSensors{chest_velocity:Option<Vec3>,object_velocity:std::collections::HashMap<i32,Vec3>,accelerations:std::collections::HashMap<i32,Vec3>}
fn sense_hazard(agent:&Agent,world:&Collision,obstacles:&[Obstacle],frames:&[Transform],chest:Vec3,velocity:Vec3,supported:bool,sensor:&mut NativeSensors,dt:f32)->Option<(i32,[f32;14])>{
    let chest_acc=sensor.chest_velocity.map_or(Vec3::ZERO,|v|(velocity-v)/dt.max(1e-6));
    sensor.chest_velocity=Some(velocity);
    sensor.accelerations.clear();
    for o in obstacles{let acc=sensor.object_velocity.get(&o.id).map_or(Vec3::ZERO,|v|(o.vel-*v)/dt.max(1e-6));sensor.accelerations.insert(o.id,acc);}
    sensor.object_velocity.clear();
    sensor.object_velocity.extend(obstacles.iter().map(|o|(o.id,o.vel)));
    let settings=hz::Settings::default();
    let support=supported.then_some((frames[3].translation+frames[6].translation)*0.5);
    let mut best:Option<hz::Impact>=None;let mut impacts=Vec::new();
    let speed=velocity.length();
    let triangles:Vec<_>=if speed>1e-6{let end=chest+velocity*settings.prediction_time;world.tris_near(chest.min(end)-Vec3::splat(2.0),chest.max(end)+Vec3::splat(2.0)).iter().map(|t|t.0).collect()}else{Vec::new()};
    for radius in [settings.probe_radius*0.5,settings.probe_radius]{
        for o in obstacles{
            if o.vel.length()<0.30&&o.half.length()<0.40&&o.inv_mass>0.15{continue}
            if let Some(hit)=hz::box_impact(o,chest,velocity,radius,settings.prediction_time){
                let h=hz::rank(hit,velocity,agent.doll.mass(),support,1.0,settings);
                if radius==settings.probe_radius*0.5{impacts.push(h)}
                if h.urgency>0.0&&best.is_none_or(|b|h.score>=b.score){best=Some(h)}
            }
        }
        if speed>1e-6{
            if let Some((distance,normal))=delirium::collision::sphere_sweep(&triangles,chest,velocity/speed,radius,speed*settings.prediction_time){
                let time=distance/speed;
                let h=hz::rank(hz::Impact{id:i32::MIN,position:chest+velocity*time-normal*radius,normal,velocity:Vec3::ZERO,
                    mass:1e10,time,speed:velocity.dot(-normal).max(0.0),urgency:0.0,score:0.0},velocity,agent.doll.mass(),support,1.0,settings);
                if h.urgency>0.0&&best.is_none_or(|b|h.score>=b.score){best=Some(h)}
            }
        }
        if best.is_some_and(|b|b.normal.dot(b.velocity.normalize_or_zero())< -0.2){break}
    }
    if let Some(h)=best{
        return Some((h.id,[h.position.x,h.position.y,h.position.z,h.normal.x,h.normal.y,h.normal.z,
            h.velocity.x,h.velocity.y,h.velocity.z,h.mass,h.time,h.urgency,1.0,hz::not_braceable(&impacts,agent.doll.mass()) as u8 as f32]));
    }
    // Original acceleration-driven possibleFutureHazard selection. The bridge
    // estimates acceleration from consecutive native velocities (not PhysX's
    // original smoothed environment-patch acceleration).
    let passive=obstacles.iter().filter_map(|o|{
        if o.vel.length()<0.30&&o.half.length()<0.40&&o.inv_mass>0.15{return None}
        let point=hz::nearest_on_box(o,chest);
        let (score,importance)=hz::passive_score(point,chest,sensor.accelerations[&o.id],chest_acc,
            if supported{Vec3::Z}else{Vec3::ZERO},1.0,0.5,true)?;
        let normal=(chest-point).normalize_or_zero();let v=o.vel+o.spin.cross(point-o.com);
        Some((score,(o.id,[point.x,point.y,point.z,normal.x,normal.y,normal.z,v.x,v.y,v.z,
            if o.inv_mass>0.0{1.0/o.inv_mass}else{1e10},1.0,0.0,importance,0.0])))
    }).max_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,h)|h);
    // Close, tangentially moving props can disturb an actor without an imminent collision.
    // Treat them as lower-priority arm placement targets, not fake impact predictions.
    passive.filter(|(_,p)|p[12]>0.20).or_else(||obstacles.iter().filter_map(|o|{
        let point=hz::nearest_on_box(o,chest);let d=chest.distance(point);
        let v=o.vel+o.spin.cross(point-o.com);
        if d>0.90 || v.length()<0.10{return None}
        let n=(chest-point).normalize_or_zero();if n.length_squared()<0.5{return None}
        let weight=(1.0-d/0.90).clamp(0.0,1.0)*(v.length()/0.40).clamp(0.0,1.0);
        if weight<0.04{return None}
        Some((weight,(o.id,[point.x,point.y,point.z,n.x,n.y,n.z,v.x,v.y,v.z,
            if o.inv_mass>0.0{1.0/o.inv_mass}else{1e10},0.65,weight*0.55,weight,0.0])))
    }).max_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,h)|h)).or(passive)
}
