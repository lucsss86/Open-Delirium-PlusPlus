//! Adapter from native world-space limb requests to Delirium's original IK and
//! muscular system. This is an integration adapter, not Morpheme's limb solver.
use super::*;
#[derive(Clone,Copy,Debug)]
pub struct ProtectionTarget { pub position:Vec3,pub normal:Vec3,pub velocity:Vec3,pub importance:f32,pub stiffness:f32,pub damping_ratio:f32 }
#[derive(Clone,Copy,Debug)]
pub struct ProtectionHead {pub gaze:Vec3,pub velocity:Vec3,pub shift:Vec3,pub look_weight:f32,pub avoid_weight:f32}
impl Agent {
    pub fn set_protection_head(&mut self,target:Option<ProtectionHead>){self.protection_head=target;}

    pub fn set_protection_targets(&mut self,targets:[Option<ProtectionTarget>;2]){self.protection_targets=targets;}
    pub fn protection_native_task_busy(&self)->bool{
        self.nm_shot.is_some()||self.nm_hit.is_some()||self.nm_gr.active||self.nm_br.active||self.nm_hf.active()
    }
    pub(super) fn apply_protection_targets(&mut self,build:&Build,frames:&[Transform]){
        if self.protection_native_task_busy(){return}
        let Some(ch)=self.ch.as_mut() else{return};
        if build.parts.len()!=21{return}
        let snap=ch.clone();let body=crate::nmdbm::Body{ch:&snap,build,doll:&self.doll,frames};
        if let Some(t)=self.protection_head {
            let neck=*crate::nmrs::NECK();
            if !self.doll.part_constrained(12) && self.doll.gone&(1<<12)==0 {
                let mut look=ch.clone();
                let mut controller=crate::nmhl::HeadLook{pos:t.gaze,vel:t.velocity,stiffness:5.0,damping:1.0,always_look:true,always_eyes_horizontal:true,..Default::default()};
                controller.activate(&mut look,&body);controller.tick(&mut look,&body);
                // Preserve balancing's spine; hazard importance blends over voluntary
                // gaze only while a native sensed threat is active.
                let gaze_weight=t.look_weight;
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
        // Add a small, contact-directed torso response to the existing balance
        // motor targets. Smoothed arm importance is already budgeted against
        // stepping demand by the native hazard network, so this fades with it.
        // No pelvis/root force, no animation takeover, and no fixed world yaw.
        if self.balance.as_ref().is_some_and(|b| b.on()) && !self.fallen {
            let chest=(frames[14].translation+frames[18].translation)*0.5;
            let up=Vec3::Z;
            let forward=(-body.pmat(10).m.c).with_z(0.0).normalize_or_zero();
            if forward.length_squared()>0.5 {
                let side_axis=up.cross(forward).normalize_or_zero();
                let mut weight=0.0f32;
                let mut direction=Vec3::ZERO;
                let mut low=0.0f32;
                for t in self.protection_targets.into_iter().flatten() {
                    let w=t.importance.clamp(0.0,1.0);
                    let delta=t.position-chest;
                    direction+=delta.with_z(0.0).normalize_or_zero()*w;
                    low+=(-delta.z/0.55).clamp(0.0,1.0)*w;
                    weight+=w;
                }
                // Passive nearby moving objects can earn a modest torso turn
                // even when the hands are not currently reaching. Use the
                // actual sensed object direction, not just compact hand targets.
                if let Some(t)=self.protection_head {
                    let w=t.look_weight.clamp(0.0,1.0)*0.8;
                    let delta=t.gaze-chest;
                    direction+=delta.with_z(0.0).normalize_or_zero()*w;
                    low+=(-delta.z/0.55).clamp(0.0,1.0)*w;
                    weight+=w;
                }
                if weight>0.025 {
                    let strength=(weight*0.5).clamp(0.0,1.0);
                    let toward=direction.normalize_or_zero();
                    // Mild shoulder turn toward side impacts; forward curl is
                    // greater for low props. Total angles are deliberately small.
                    let yaw=(forward.cross(toward).dot(up)*0.52).clamp(-0.52,0.52)*strength;
                    let curl=(0.055+0.19*(low/weight).clamp(0.0,1.0))*strength;
                    let original=crate::nmrs::incoming_rows(&build.links,frames);
                    let mut pose=frames.to_vec();
                    for (k,fraction) in [(7usize,0.08f32),(8,0.26),(9,0.62),(10,1.0)] {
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
                            let delta=(after[axis]-before[axis]).clamp(-0.20,0.20);
                            ch.eff[j].desired[axis]+=delta;
                        }
                    }
                }
            }
        }
        for (side,target) in self.protection_targets.into_iter().enumerate(){
            let Some(t)=target.filter(|t|t.importance>0.0) else{continue};
            let l=crate::nmshot::limb(side);
            if l.p.iter().any(|&p|self.doll.gone&(1<<p)!=0||self.doll.part_constrained(p)){continue}
            let old:Vec<_>=l.e.iter().map(|&j|ch.eff[j].desired).collect();
            let sign=if side==0{1.0}else{-1.0};
            crate::nmdbm::limb_ik(&body,ch,l.e[1],l.e[2],l.p[0],l.p[3],t.position,0.0,0.0,sign,1.0,t.velocity,None);
            crate::nmpa::share(ch,frames,l.e[0],l.e[1]);
            let mut output=crate::nmshot::Out::default();
            let mut ctx=crate::nmshot::Ctx::new(ch,&body,&mut output,false);
            crate::nmshot::Shot::wrist(&mut ctx,l,t.position,t.normal,sign);
            for (&j,before) in l.e.iter().zip(old){
                for k in 0..3{ch.eff[j].desired[k]=before[k]+(ch.eff[j].desired[k]-before[k])*t.importance;}
                if t.stiffness>0.0 {
                    let strength=t.stiffness*t.stiffness;
                    ch.eff[j].strength+=(strength-ch.eff[j].strength)*t.importance;
                    ch.eff[j].damping+=(2.0*t.stiffness*t.damping_ratio-ch.eff[j].damping)*t.importance;
                }
                ch.eff[j].oppose_gravity=t.importance;
            }
        }
    }
}
