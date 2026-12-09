//! Optional external physical appendages. The host owns additional bodies and joints.
use super::*;
#[repr(C)]
#[derive(Clone,Copy)]
pub struct NmAppendageJoint {
    pub parent_part:i32,
    pub parent_q:[f32;4], pub parent_w:[f32;3],
    pub child_q:[f32;4], pub child_w:[f32;3],
    pub neutral_q:[f32;4], pub reaction_q:[f32;4],
    pub stiffness:f32, pub damping:f32, pub max_torque:f32, pub weight:f32,
}
#[repr(C)]
#[derive(Clone,Copy,Debug)]
pub struct NmAppendageDrive { pub torque:[f32;3], pub weight:f32, pub state:i32 }
fn q(v:[f32;4])->Option<Quat>{
    let r=Quat::from_xyzw(v[0],v[1],v[2],v[3]); let n=r.length_squared();
    (n.is_finite()&&n>1e-8).then(||r.normalize())
}
fn v(a:[f32;3])->Option<Vec3>{a.iter().all(|x|x.is_finite()).then(||Vec3::from_array(a))}
fn drive(p:Quat,pw:Vec3,c:Quat,cw:Vec3,target:Quat,kp:f32,kd:f32,cap:f32,weight:f32)->Vec3{
    let mut e=(p*target*c.inverse()).normalize();if e.w<0.0{e=-e;}
    let t=(e.to_scaled_axis()*kp-(cw-pw)*kd)*weight;let len=t.length();
    if !len.is_finite(){Vec3::ZERO}else if len>cap{t*(cap/len)}else{t}
}
/// Host world Z-up, radians/second; torque/gains in host units. Apply equal and
/// opposite torques to physically constrained bodies. No native topology change.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_appendage_drives(a:*const NmAgent,input:*const NmAppendageJoint,out:*mut NmAppendageDrive,count:i32)->i32{
    let a=agent_ref!(a);
    if !(0..=64).contains(&count){return fail(NM_E_ARG,"appendage batch limit is 64");}
    if count==0{return 0;}
    if input.is_null()||out.is_null(){return fail(NM_E_ARG,"null appendage arrays");}
    let joints=unsafe{std::slice::from_raw_parts(input,count as usize)};
    let reaction=a.shot.is_some()||a.blast.is_some()||a.fire.is_some()||a.grab.is_some()||a.tackle.is_some()||a.fall.is_some()||a.shock>0.0||a.agent.fallen;
    let mut result=Vec::with_capacity(count as usize);
    let frames:Vec<_>=if joints.iter().any(|j|j.parent_part>=0){a.agent.doll.frames().collect()}else{vec![]};
    for j in joints{
        if ![j.stiffness,j.damping,j.max_torque].iter().all(|f|(0.0..=10000.0).contains(f))||!(0.0..=1.0).contains(&j.weight){return fail(NM_E_ARG,"invalid appendage gains");}
        let (Some(child),Some(cw),Some(neutral),Some(react))=(q(j.child_q),v(j.child_w),q(j.neutral_q),q(j.reaction_q))else{return fail(NM_E_ARG,"invalid appendage pose");};
        let mut state=if a.dead{2}else if reaction{1}else{0};
        let (parent,pw)=if j.parent_part==-1{
            let (Some(parent),Some(pw))=(q(j.parent_q),v(j.parent_w))else{return fail(NM_E_ARG,"invalid external parent");};(parent,pw)
        }else if j.parent_part>=0{
            let k=j.parent_part as usize;
            let Some(frame)=frames.get(k)else{return fail(NM_E_ARG,"unknown native parent part");};
            if unsafe{nm_agent_is_severed(a,j.parent_part)}==1{state=3;}
            (frame.rotation,a.agent.doll.motion(k).1/a.u.time())
        }else{return fail(NM_E_ARG,"invalid parent part");};
        let weight=if state>=2{0.0}else if state==1{j.weight*0.65}else{j.weight};
        let t=drive(parent,pw,child,cw,if state==1{react}else{neutral},j.stiffness,j.damping,j.max_torque,weight);
        result.push(NmAppendageDrive{torque:t.to_array(),weight,state});
    }
    unsafe{std::ptr::copy_nonoverlapping(result.as_ptr(),out,result.len());} count
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn zero_at_rest(){assert_eq!(drive(Quat::IDENTITY,Vec3::ZERO,Quat::IDENTITY,Vec3::ZERO,Quat::IDENTITY,10.0,2.0,50.0,1.0),Vec3::ZERO);}
    #[test]fn bounded_and_signed(){let t=drive(Quat::IDENTITY,Vec3::ZERO,Quat::from_rotation_x(1.0),Vec3::ZERO,Quat::IDENTITY,100.0,0.0,2.0,1.0);assert!(t.x<0.0&&t.length()<=2.00001);}
    #[test]fn quaternion_sign_invariant(){let a=Quat::from_rotation_y(0.5);let f=|c|drive(Quat::IDENTITY,Vec3::ZERO,c,Vec3::ZERO,Quat::IDENTITY,20.0,1.0,100.0,1.0);assert!((f(a)-f(-a)).length()<1e-5);}
    #[test]fn release_zero(){assert_eq!(drive(Quat::IDENTITY,Vec3::ZERO,Quat::from_rotation_x(1.0),Vec3::Y,Quat::IDENTITY,100.0,10.0,20.0,0.0),Vec3::ZERO);}
}
