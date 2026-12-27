//! Adapter from native world-space limb requests to Delirium's original IK and
//! muscular system. This is an integration adapter, not Morpheme's limb solver.
use super::*;
#[derive(Clone,Copy,Debug)]
pub struct ProtectionTarget { pub position:Vec3,pub normal:Vec3,pub velocity:Vec3,pub importance:f32,pub stiffness:f32,pub damping_ratio:f32,pub wall:bool,pub brace:bool,pub reach_hint:Vec3 }
#[derive(Clone,Copy,Debug)]
pub struct ProtectionHead {pub gaze:Vec3,pub velocity:Vec3,pub shift:Vec3,pub look_weight:f32,pub avoid_weight:f32}
impl Agent {
    pub fn set_protection_head(&mut self,target:Option<ProtectionHead>){self.protection_head=target;}

    pub fn set_protection_targets(&mut self,targets:[Option<ProtectionTarget>;2]){self.protection_targets=targets;}
    pub fn network_balance_config(&self)->ConfigureBalance{self.config}
    pub fn protection_other_task_busy(&self)->bool{
        self.nm_shot.is_some()||self.nm_hit.is_some()||self.nm_gr.active
    }
    pub fn protection_native_task_busy(&self)->bool{
        self.protection_other_task_busy()||self.nm_br.active
    }
    /// Release only network-owned bracing. The original deactivation's DBM
    /// stop is inappropriate when returning control to the existing balancer.
    pub fn release_network_brace(&mut self){
        self.brace=None;self.nm_br.active=false;self.nm_br_msg=None;self.nm_br_started=None;
        self.nm_head.deactivate();self.nm_twist.deactivate();
    }
    pub(super) fn apply_protection_targets(&mut self,build:&Build,frames:&[Transform]){
        if self.protection_other_task_busy(){return}
        let falling=self.nm_hf.active()||self.nm_cf.as_ref().is_some_and(|f|f.active);
        let Some(ch)=self.ch.as_mut() else{return};
        if build.parts.len()!=21{return}
        let snap=ch.clone();let body=crate::nmdbm::Body{ch:&snap,build,doll:&self.doll,frames};
        if let Some(t)=self.protection_head.filter(|_|!falling) {
            let neck=*crate::nmrs::NECK();
            if !self.doll.part_constrained(12) && self.doll.gone&(1<<12)==0 {
                let mut look=ch.clone();
                let mut controller=crate::nmhl::HeadLook{pos:t.gaze,vel:t.velocity,stiffness:5.0,damping:1.0,always_look:true,always_eyes_horizontal:true,..Default::default()};
                controller.activate(&mut look,&body);controller.tick(&mut look,&body);
                // Preserve balancing's spine; hazard importance blends over voluntary
                // gaze only while a native sensed threat is active.
                let gaze_weight=t.look_weight.clamp(0.0,1.0);
                for i in neck {for axis in 0..3{ch.eff[i].desired[axis]+=(look.eff[i].desired[axis]-ch.eff[i].desired[axis])*gaze_weight;}}
                if t.avoid_weight>0.0 && t.shift.length_squared()>1e-8 {
                    let base=frames[10].translation;let from=(frames[12].translation-base).normalize_or(Vec3::Z);
                    let to=(frames[12].translation+t.shift.clamp_length_max(0.18)-base).normalize_or(from);
                    let swing=Quat::from_rotation_arc(from,to);
                    let mut pose=frames.to_vec();
                    for k in [11usize,12]{pose[k].rotation=swing*pose[k].rotation;}
                    let rows=crate::nmrs::incoming_rows(&build.links,&pose);
                    for i in neck {let target=ch.incoming_angle(i,&rows);for axis in 0..3{
                        ch.eff[i].desired[axis]+=(target[axis]-ch.eff[i].desired[axis])*t.avoid_weight;
                    }}
                }
            }
        }
        // Arm reach drives the extra spine motion, not the head's attention.
        // Only contribute the angular demand outside a comfortable arm cone.
        // Keep the pelvis and the original dynamic balancer in control.
        if !falling && self.balance.as_ref().is_some_and(|b| b.on()) && !self.fallen {
            let chest=(frames[14].translation+frames[18].translation)*0.5;
            let up=Vec3::Z;
            let right=(frames[18].translation-frames[14].translation).with_z(0.0).normalize_or_zero();
            let forward=up.cross(right).normalize_or_zero();
            if forward.length_squared()>0.5 {
                let side_axis=up.cross(forward).normalize_or_zero();
                let (mut yaw_sum,mut curl_sum,mut weight)=(0.0f32,0.0f32,0.0f32);
                for (side,t) in self.protection_targets.iter().enumerate() {
                    let Some(t)=t.filter(|t|t.brace&&!t.wall&&t.importance>0.04) else{continue};
                    let (shoulder,elbow,hand)=if side==0{(14,15,16)}else{(18,19,20)};
                    if [shoulder,elbow,hand].iter().any(|&k|self.doll.gone&(1<<k)!=0||self.doll.part_constrained(k)){continue}
                    let d=t.position-frames[shoulder].translation;
                    let length=frames[shoulder].translation.distance(frames[elbow].translation)+frames[elbow].translation.distance(frames[hand].translation);
                    let reach=(d.length()/length.max(0.1)).clamp(0.0,1.2);
                    let direction=d.with_z(0.0).normalize_or_zero();
                    let yaw=forward.cross(direction).dot(up).atan2(forward.dot(direction));
                    let pitch=(-d.z).atan2(d.with_z(0.0).length().max(0.06));
                    let outside=(yaw.abs()-0.42).max(0.0)*yaw.signum();
                    let hand_drop=(frames[shoulder].translation.z-frames[hand].translation.z).max(0.0);
                    // Arm placement includes guard offsets. Do not mistake the
                    // normally low resting hands or an interception offset for a
                    // low object. Both an active reach and a below-chest object
                    // are required; downward arm travel then controls the bend.
                    let low=((chest.z-t.reach_hint.z-0.08)/0.34).clamp(0.0,1.0);
                    let down=low*(pitch.max(0.0).max(hand_drop/length.max(0.1)*0.7)-0.10).max(0.0);
                    let down=down.max(low*0.42*reach.clamp(0.0,1.0));
                    let w=t.importance*((reach-0.20)/0.65).clamp(0.0,1.0);
                    yaw_sum+=outside.clamp(-0.85,0.85)*w;
                    curl_sum+=down.clamp(0.0,0.75)*w;
                    weight+=w;
                }
                if weight>0.025 {
                    let yaw=(yaw_sum/weight.max(1.0)*0.48).clamp(-0.38,0.38);
                    let curl=(curl_sum/weight.max(0.20)*0.85).clamp(0.0,0.38);
                    let original=crate::nmrs::incoming_rows(&build.links,frames);
                    let mut pose=frames.to_vec();
                    for (k,fraction) in [(7usize,0.06f32),(8,0.23),(9,0.60),(10,1.0)] {
                        if self.doll.gone&(1<<k)==0 && !self.doll.part_constrained(k) {
                            let q=Quat::from_axis_angle(up,yaw*fraction)*Quat::from_axis_angle(side_axis,curl*fraction);
                            pose[k].rotation=q*pose[k].rotation;
                        }
                    }
                    let changed=crate::nmrs::incoming_rows(&build.links,&pose);
                    for j in *crate::nmrs::SPINE() {
                        let part=ch.joints[j].child;
                        if self.doll.gone&(1<<part)!=0 || self.doll.part_constrained(part){continue}
                        let before=ch.incoming_angle(j,&original);
                        let after=ch.incoming_angle(j,&changed);
                        for axis in 0..3 {
                            let delta=(after[axis]-before[axis]).clamp(-0.18,0.18);
                            ch.eff[j].desired[axis]+=delta;
                        }
                    }
                }
            }
        }
        for (side,target) in self.protection_targets.into_iter().enumerate(){
            let Some(mut t)=target.filter(|t|t.importance.is_finite()&&t.importance>0.0) else{continue};
            t.importance=t.importance.clamp(0.0,1.0);
            // Native fall protection retains priority; only imminent bracing contributes.
            if falling {
                if !t.brace {continue}
                t.importance*=0.25;
            }
            let l=crate::nmshot::limb(side);
            if l.p.iter().any(|&p|self.doll.gone&(1<<p)!=0||self.doll.part_constrained(p)){continue}
            let old:Vec<_>=l.e.iter().map(|&j|ch.eff[j].desired).collect();
            let sign=if side==0{1.0}else{-1.0};
            if t.wall {
                // Reuse the original Delirium Brace::reach_arms convention:
                // native elbow lead, clavicle follow and palm-normal wrist.
                let normal=self.doll.hit[l.p[3]].map(|(_,n,_)|n).filter(|n|n.dot(t.normal)>0.5).unwrap_or(t.normal);
                crate::nmdbm::limb_ik(&body,ch,l.e[1],l.e[2],l.p[0],l.p[3],t.position,0.0,1.0,sign,1.0,self.doll.vel(l.p[0]).0,None);
                crate::nmcf::clav_follow(ch,l.e[0],l.e[1]);
                let mut output=crate::nmshot::Out::default();
                let mut ctx=crate::nmshot::Ctx::new(ch,&body,&mut output,false);
                crate::nmbr::brace_wrist(&mut ctx,l,normal,sign);
            }else{
                crate::nmdbm::limb_ik(&body,ch,l.e[1],l.e[2],l.p[0],l.p[3],t.position,0.0,0.0,sign,1.0,t.velocity,None);
                crate::nmpa::share(ch,frames,l.e[0],l.e[1]);
                let mut output=crate::nmshot::Out::default();
                let mut ctx=crate::nmshot::Ctx::new(ch,&body,&mut output,false);
                crate::nmshot::Shot::wrist(&mut ctx,l,t.position,t.normal,sign);
            }
            for (&j,before) in l.e.iter().zip(old){
                for k in 0..3{ch.eff[j].desired[k]=before[k]+(ch.eff[j].desired[k]-before[k])*t.importance;}
                if t.stiffness>0.0 {
                    let strength=t.stiffness*t.stiffness;
                    ch.eff[j].strength+=(strength-ch.eff[j].strength)*t.importance;
                    ch.eff[j].damping+=(2.0*t.stiffness*t.damping_ratio-ch.eff[j].damping)*t.importance;
                }
                // Blend gravity compensation as well as pose and muscle strength.
                ch.eff[j].oppose_gravity+=(1.0-ch.eff[j].oppose_gravity)*t.importance.clamp(0.0,1.0);
            }
        }
    }
}
