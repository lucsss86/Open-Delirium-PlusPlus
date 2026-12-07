use super::*;
use delirium::nm::BodyTurnConfig;
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_bodyturn_configure(a:*mut NmAgent,mode:i32,p:*const f32,len:i32)->i32{
    let a=agent!(a);if !(0..=1).contains(&mode){return fail(NM_E_ARG,"BodyTurn mode: 0 whole body, 1 upper body")}
    let mut c=BodyTurnConfig{upper_only:mode==1,..Default::default()};
    if !p.is_null(){if len!=7{return fail(NM_E_ARG,"BodyTurn needs 7 configuration floats")}
        let p=unsafe{std::slice::from_raw_parts(p,7)};
        (c.max_rate,c.acceleration,c.weight,c.upper_limit,c.stiffness,c.damping,c.timeout)=(p[0],p[1],p[2],p[3],p[4],p[5],p[6]);
    }else if len!=0{return fail(NM_E_ARG,"null BodyTurn configuration")}
    match a.agent.bodyturn_configure(c){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_bodyturn_direction(a:*mut NmAgent,d:*const f32)->i32{
    let a=agent!(a);if d.is_null(){return fail(NM_E_ARG,"null BodyTurn direction")}
    match a.agent.bodyturn_direction(unsafe{v3(d)}){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
/// Heading only: does not create movement or change locomotion speed.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_bodyturn_velocity(a:*mut NmAgent,v:*const f32)->i32{
    let a=agent!(a);if v.is_null(){return fail(NM_E_ARG,"null movement velocity")}
    let v=unsafe{v3(v)};if !v.is_finite(){return fail(NM_E_ARG,"nonfinite movement velocity")}
    if v.with_z(0.0).length_squared()<0.0025{return 0}
    match a.agent.bodyturn_direction(v){Ok(())=>0,Err(e)=>fail(NM_E_ARG,e)}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_bodyturn_stop(a:*mut NmAgent)->i32{let a=agent!(a);a.agent.bodyturn_stop();0}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_bodyturn_lock(a:*mut NmAgent,on:i32)->i32{let a=agent!(a);a.agent.bodyturn_lock(on!=0);0}
/// enabled, requested yaw, physical pelvis yaw, yaw error, requested angular
/// rate, effective weight, balance active, reason (1 lock,2 reaction,4 unsafe,
/// 8 expired,16 no target). Z-up yaw is radians about +Z from +Y.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_agent_bodyturn_status(a:*const NmAgent,out:*mut f32,len:i32)->i32{
    let a=agent_ref!(a);if out.is_null()||len<8{return fail(NM_E_ARG,"BodyTurn status needs 8 floats")}
    unsafe{std::ptr::copy_nonoverlapping(a.agent.bodyturn_status().as_ptr(),out,8)};8
}
