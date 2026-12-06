//! Adapter from native world-space limb requests to Delirium's original IK and
//! muscular system. This is an integration adapter, not Morpheme's limb solver.
use super::*;
#[derive(Clone,Copy,Debug)]
pub struct ProtectionTarget { pub position:Vec3,pub normal:Vec3,pub velocity:Vec3,pub importance:f32,pub stiffness:f32,pub damping_ratio:f32 }
impl Agent {
    pub fn set_protection_targets(&mut self,targets:[Option<ProtectionTarget>;2]){self.protection_targets=targets;}
    pub fn protection_native_task_busy(&self)->bool{
        self.nm_shot.is_some()||self.nm_hit.is_some()||self.nm_gr.active||self.nm_br.active||self.nm_hf.active()
    }
    pub(super) fn apply_protection_targets(&mut self,build:&Build,frames:&[Transform]){
        if self.protection_native_task_busy(){return}
        let Some(ch)=self.ch.as_mut() else{return};
        if build.parts.len()!=21{return}
        let snap=ch.clone();let body=crate::nmdbm::Body{ch:&snap,build,doll:&self.doll,frames};
        for (side,target) in self.protection_targets.into_iter().enumerate(){
            let Some(t)=target.filter(|t|t.importance>0.0) else{continue};
            let l=crate::nmshot::limb(side);
            if l.p.iter().any(|&p|self.doll.gone&(1<<p)!=0){continue}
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
