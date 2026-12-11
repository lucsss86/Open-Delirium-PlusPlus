//! Authored optional physical-animation integration API.
use super::*;
use delirium::nm::{PsAnimateStableConfig,PsBalanceMode};
pub(super) fn gate(a:&mut NmAgent){
    let hard=a.dead||a.more.network.external_lock||a.more.pose.is_some()||a.more.learned.is_some();
    let reaction=a.shot.is_some()||a.blast.is_some()||a.fire.is_some()||a.grab.is_some()||a.tackle.is_some()
        ||a.fall.is_some()||a.shock>0.0||a.more.script.is_some()||a.more.sit.is_some();
    a.agent.psanimate_host_state(hard,reaction);
    a.agent.bodyturn_host_lock(hard||reaction);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_psanimate_configure(a:*mut NmAgent,mode:i32,params:*const f32,len:i32)->i32{
    let a=agent!(a);let mode=match mode{0=>PsBalanceMode::Adaptive,1=>PsBalanceMode::BalancerPriority,2=>PsBalanceMode::Developer,3=>PsBalanceMode::SoftIdle,_=>return fail(NM_E_ARG,"invalid PS balance mode")};
    let mut c=PsAnimateStableConfig{mode,..Default::default()};
    if !params.is_null(){if len!=8{return fail(NM_E_ARG,"PS configuration requires 8 floats")}
        let p=unsafe{std::slice::from_raw_parts(params,8)};
        (c.weight,c.stiffness,c.damping_ratio,c.blend_in,c.blend_out,c.max_speed,c.timeout,c.balance_influence)=(p[0],p[1],p[2],p[3],p[4],p[5],p[6],p[7]);
    }else if len!=0{return fail(NM_E_ARG,"null PS configuration")}
    match a.agent.psanimate_configure(c){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_psanimate_pose(a:*mut NmAgent,pose:*const f32,parts:i32)->i32{
    let a=agent!(a);if pose.is_null()||parts!=21||parts as usize!=a.build.parts.len(){return fail(NM_E_ARG,"PS pose requires 21 transforms")}
    let p=unsafe{std::slice::from_raw_parts(pose,147)};if !p.iter().all(|v|v.is_finite()){return fail(NM_E_ARG,"nonfinite PS pose")}
    let mut transforms=Vec::with_capacity(21);
    for row in p.chunks_exact(7){let q=Quat::from_xyzw(row[3],row[4],row[5],row[6]);
        if !q.length_squared().is_finite()||q.length_squared()<1e-8{return fail(NM_E_ARG,"invalid PS quaternion")}
        transforms.push(Transform::from_rotation(q.normalize()));}
    let Some(ch)=a.agent.character()else{return fail(NM_E_STATE,"no native effectors")};
    let rows=delirium::nmrs::incoming_rows(&a.build.links,&transforms);
    let angles:Vec<_>=(0..ch.eff.len()).map(|i|ch.incoming_angle(i,&rows)).collect();
    match a.agent.psanimate_targets(&angles,false){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_joint_count(a:*const NmAgent)->i32{
    let a=agent_ref!(a);a.agent.character().map_or(0,|ch|ch.eff.len() as i32)
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_joint_part(a:*const NmAgent,i:i32)->i32{
    let a=agent_ref!(a);match a.agent.character().and_then(|ch|ch.joints.get(i as usize)){Some(j)=>j.child as i32,None=>fail(NM_E_ARG,"invalid PS joint")}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_base_angles(a:*const NmAgent,out:*mut f32,count:i32)->i32{
    let a=agent_ref!(a);let Some(ch)=a.agent.character()else{return fail(NM_E_STATE,"no native effectors")};
    if out.is_null(){return ch.eff.len() as i32}if count<ch.eff.len() as i32{return fail(NM_E_ARG,"PS angle buffer too short")}
    for (i,e) in ch.eff.iter().enumerate(){unsafe{std::ptr::copy_nonoverlapping(e.desired.as_ptr(),out.add(i*3),3)}}ch.eff.len() as i32
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_angles(a:*mut NmAgent,p:*const f32,count:i32,additive:i32)->i32{
    let a=agent!(a);let n=a.agent.character().map_or(0,|ch|ch.eff.len());
    if p.is_null()||count as usize!=n||n==0||!(0..=1).contains(&additive){return fail(NM_E_ARG,"invalid PS angle array")}
    let p=unsafe{std::slice::from_raw_parts(p,n*3)};let t:Vec<_>=p.chunks_exact(3).map(|v|[v[0],v[1],v[2]]).collect();
    match a.agent.psanimate_targets(&t,additive!=0){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_weights(a:*mut NmAgent,w:*const f32,count:i32)->i32{
    let a=agent!(a);let n=a.agent.character().map_or(0,|ch|ch.eff.len());
    if w.is_null()||count as usize!=n||n==0{return fail(NM_E_ARG,"invalid PS weights")}
    match a.agent.psanimate_joint_weights(unsafe{std::slice::from_raw_parts(w,n)}){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_stop(a:*mut NmAgent,immediate:i32)->i32{let a=agent!(a);a.agent.psanimate_stop(immediate!=0);0}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_lock(a:*mut NmAgent,on:i32)->i32{let a=agent!(a);a.agent.psanimate_lock(on!=0);0}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_override_reactions(a:*mut NmAgent,on:i32)->i32{
    let a=agent!(a);match a.agent.psanimate_override_reactions(on!=0){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_status(a:*const NmAgent,out:*mut f32,len:i32)->i32{
    let a=agent_ref!(a);if out.is_null()||len<8{return fail(NM_E_ARG,"PS status requires 8 floats")}
    unsafe{std::ptr::copy_nonoverlapping(a.agent.psanimate_status().as_ptr(),out,8)};8
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_psanimate_effective_weights(a:*const NmAgent,out:*mut f32,count:i32)->i32{
    let a=agent_ref!(a);let n=a.agent.character().map_or(0,|ch|ch.eff.len());let w=a.agent.psanimate_effective_weights();
    if out.is_null(){return n as i32}if count<n as i32{return fail(NM_E_ARG,"PS weight buffer too short")}
    for i in 0..n{unsafe{*out.add(i)=w.get(i).copied().unwrap_or(0.0)}}n as i32
}
