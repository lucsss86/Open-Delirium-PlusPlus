//! Contact-only, two-way social grip. No world pin or collision-mask change.
use super::{NmAgent, Vec3, Quat, NM_MODE_FOLLOW, NM_E_ARG, fail};
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT: AtomicU64 = AtomicU64::new(1);
const HANDS: [usize;2] = [16,20];
const TARGETS: [usize;11] = [0,7,8,9,10,14,15,18,19,1,4];

#[derive(Clone,Copy)]
struct Link { target:u64, part:usize, palm:Vec3, anchor:Vec3, age:f32, fatigue:f32 }
#[derive(Default)]
pub(super) struct Social { group:i32, id:u64, links:[Option<Link>;2], retry:[f32;2] }
impl Social {
    pub(super) fn mask(&self)->u8 { (self.links[0].is_some() as u8) | ((self.links[1].is_some() as u8)<<1) }
}
/// Group 0 is disabled; equal positive group IDs alone permit contact grips.
/// Logical identities are never reused if a host destroys/replaces an actor.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_social_policy(a:*mut NmAgent, group:i32)->i32 {
    let Some(a)=(unsafe {a.as_mut()}) else {return fail(NM_E_ARG,"null agent")};
    let s=&mut a.more.social;
    if s.group!=group.max(0) {s.links=[None;2];s.retry=[0.0;2];}
    s.group=group.max(0);
    if s.group>0 && s.id==0 {s.id=NEXT.fetch_add(1,Ordering::Relaxed);}
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_social_grip_mask(a:*const NmAgent)->i32 {
    unsafe {a.as_ref()}.map_or(-1,|a|a.more.social.mask() as i32)
}

fn eligible(a:&NmAgent)->bool {
    if a.dead || a.mode==NM_MODE_FOLLOW || a.more.alone || a.more.social.group==0 || a.build.parts.len()!=21{return false}
    #[cfg(feature="hybrid")]
    {super::hybrid::social_allowed(a)}
    #[cfg(not(feature="hybrid"))]
    {false}
}
fn risk(a:&NmAgent)->bool {
    #[cfg(feature="hybrid")]
    {super::hybrid::social_risk(a)}
    #[cfg(not(feature="hybrid"))]
    {let _=a;false}
}
fn valid_part(a:&NmAgent,k:usize)->bool {
    a.agent.doll.gone&(1<<k)==0 && a.agent.doll.contact_off&(1<<k)==0
}
fn frame(a:&NmAgent,k:usize)->(Vec3,Quat){
    let t=a.agent.doll.frames().nth(k).unwrap();
    (t.translation,t.rotation)
}
fn at(a:&NmAgent,k:usize,local:Vec3)->(Vec3,Vec3){
    let (p,q)=frame(a,k);let offset=q*local;
    let (v,w)=a.agent.doll.motion(k);(p+offset,v+w.cross(offset))
}
pub(super) fn step(list:&mut [&mut NmAgent],dt:f32){
    if !dt.is_finite() || dt<=0.0{return}
    let dt=dt.min(1.0/30.0);
    let active:Vec<bool>=list.iter().map(|a|eligible(a)).collect();
    if active.iter().filter(|&&x|x).count()<2 {
        for a in list.iter_mut(){a.more.social.links=[None;2];}
        return
    }
    let centers:Vec<Vec3>=list.iter().map(|a|a.agent.doll.com().0).collect();
    // All pair impulses are collected before writing any body, avoiding
    // actor-order and worker-scheduling changes to the measured contact.
    let mut impulses:Vec<(usize,usize,Vec3,Vec3)>=Vec::new();
    for i in 0..list.len(){
        if !active[i]{list[i].more.social.links=[None;2];continue}
        let group=list[i].more.social.group;
        let risky=risk(list[i]);
        for (side,hand) in HANDS.into_iter().enumerate(){
            let mut link=list[i].more.social.links[side];
            let retry=(list[i].more.social.retry[side]-dt).max(0.0);
            list[i].more.social.retry[side]=retry;
            if !valid_part(list[i],hand)||list[i].agent.doll.part_constrained(hand){
                list[i].more.social.links[side]=None;continue
            }
            if link.is_none() && retry==0.0 && risky {
                let (hp,hq)=frame(list[i],hand);
                let mut best=f32::MAX;
                for j in 0..list.len(){
                    if i==j || !active[j] || list[j].more.social.group!=group || centers[i].distance_squared(centers[j])>4.84{continue}
                    for part in TARGETS {
                        if !valid_part(list[j],part){continue}
                        let (tp,tq)=frame(list[j],part);
                        if hp.distance_squared(tp)>0.65*0.65{continue}
                        let Some((p,q))=list[i].agent.doll.social_palm_contact(&list[i].build,hand,&list[j].agent.doll,&list[j].build,part) else {continue};
                        let (v,_)=list[i].agent.doll.motion(hand);
                        let (w,_)=list[j].agent.doll.motion(part);
                        if (v-w).length_squared()>25.0 {continue}
                        let score=hp.distance_squared(q);
                        if score<best {
                            best=score;
                            link=Some(Link{target:list[j].more.social.id,part,palm:hq.inverse()*(p-hp),anchor:tq.inverse()*(q-tp),age:0.0,fatigue:0.0});
                        }
                    }
                }
            }
            let Some(mut g)=link else {continue};
            let Some(j)=(0..list.len()).find(|&j|j!=i&&active[j]&&list[j].more.social.id==g.target&&list[j].more.social.group==group&&valid_part(list[j],g.part)) else {
                list[i].more.social.links[side]=None;list[i].more.social.retry[side]=0.35;continue
            };
            let (p,pv)=at(list[i],hand,g.palm);
            let (q,qv)=at(list[j],g.part,g.anchor);
            let gap=q-p;g.age+=dt;
            // No permanent sticking: fatigue grows faster under load; quiet
            // supported contact also releases unless the survival need persists.
            let mass=list[i].agent.doll.mass().min(list[j].agent.doll.mass());
            let load=(gap.length()/0.24).clamp(0.0,1.0);
            g.fatigue+=dt*(0.15+0.65*load+if risky{0.0}else{0.7});
            if !gap.is_finite() || gap.length_squared()>0.28*0.28 || g.fatigue>=1.0 || (g.age>0.45&&!risky) {
                list[i].more.social.links[side]=None;list[i].more.social.retry[side]=0.65;continue
            }
            let strength=mass*9.81*0.65*(1.0-g.fatigue*0.75);
            let force=(gap*mass*28.0+(qv-pv)*mass*2.8).clamp_length_max(strength);
            let impulse=force*dt;
            impulses.push((i,hand,p,impulse));
            impulses.push((j,g.part,q,-impulse));
            list[i].more.social.links[side]=Some(g);
        }
    }
    for (i,k,p,j) in impulses {list[i].agent.doll.impulse(k,p,j);}
}
