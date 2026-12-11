//! PSAnimateStable is an authored integration layer, not an original NM task.
//! It changes a copy of the outgoing muscle/constraint drive only. The native
//! character, balancer, incoming animation and physical transforms remain owned
//! by their existing controllers. No restoration writes are needed on release.
use super::*;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PsBalanceMode { Adaptive=0, BalancerPriority=1, Developer=2, SoftIdle=3 }
#[derive(Clone,Copy,Debug)]
pub struct PsAnimateStableConfig {
    pub mode:PsBalanceMode,pub weight:f32,pub stiffness:f32,pub damping_ratio:f32,
    pub blend_in:f32,pub blend_out:f32,pub max_speed:f32,pub timeout:f32,
    pub balance_influence:f32,
}
impl Default for PsAnimateStableConfig {
    fn default()->Self{Self{mode:PsBalanceMode::Adaptive,weight:1.0,stiffness:12.0,
        damping_ratio:1.0,blend_in:0.12,blend_out:0.18,max_speed:4.0,timeout:0.5,balance_influence:1.0}}
}
impl PsAnimateStableConfig {
    pub fn valid(&self)->bool{
        [self.weight,self.stiffness,self.damping_ratio,self.blend_in,self.blend_out,self.max_speed,self.timeout,self.balance_influence]
            .iter().all(|x|x.is_finite())
            &&(0.0..=1.0).contains(&self.weight)&&(0.0..=32.0).contains(&self.stiffness)
            &&(0.2..=3.0).contains(&self.damping_ratio)&&(0.0..=5.0).contains(&self.blend_in)
            &&(0.0..=5.0).contains(&self.blend_out)&&self.max_speed>0.0&&self.max_speed<=100.0
            &&(0.0..=60.0).contains(&self.timeout)&&(0.0..=1.0).contains(&self.balance_influence)
    }
}
#[derive(Default)]
pub(super) struct PsAnimateStable {
    enabled:bool,config:PsAnimateStableConfig,targets:Vec<[f32;3]>,smoothed:Vec<[f32;3]>,
    weights:Vec<f32>,effective:Vec<f32>,additive:bool,age:f32,external_lock:bool,
    host_lock:bool,host_reaction:bool,override_reactions:bool,status:[f32;8],
}
pub fn ps_blend(current:f32,target:f32,seconds:f32,dt:f32)->f32{
    if seconds<=0.0{return target}
    let x=current+(target-current)*(1.0-(-dt/seconds).exp());
    if target==0.0&&x<0.0001{0.0}else{x}
}
impl Agent {
    pub fn psanimate_configure(&mut self,c:PsAnimateStableConfig)->Result<(),&'static str>{
        if !c.valid(){return Err("invalid PSAnimateStable configuration")}
        let Some(ch)=self.ch.as_ref()else{return Err("native effectors required")};
        if self.doll.frames().count()!=21{return Err("PSAnimateStable requires the Fred 21-part layout")}
        let s=&mut self.psanimate;s.config=c;s.enabled=true;s.weights.resize(ch.eff.len(),1.0);s.effective.resize(ch.eff.len(),0.0);
        if c.mode!=PsBalanceMode::Developer{s.override_reactions=false;}
        s.status[0]=1.0;s.status[1]=c.mode as u8 as f32;Ok(())
    }
    pub fn psanimate_targets(&mut self,targets:&[[f32;3]],additive:bool)->Result<(),&'static str>{
        let n=self.ch.as_ref().map_or(0,|ch|ch.eff.len());
        if n==0||targets.len()!=n||!targets.iter().flatten().all(|v|v.is_finite()){return Err("one finite angle triple per effector required")}
        let s=&mut self.psanimate;if s.additive!=additive{s.smoothed.clear();}
        s.additive=additive;s.targets=targets.to_vec();s.age=0.0;Ok(())
    }
    pub fn psanimate_joint_weights(&mut self,w:&[f32])->Result<(),&'static str>{
        if self.ch.as_ref().is_none_or(|ch|w.len()!=ch.eff.len())||!w.iter().all(|x|x.is_finite()&&(0.0..=1.0).contains(x)){return Err("one 0..1 weight per effector required")}
        self.psanimate.weights=w.to_vec();Ok(())
    }
    pub fn psanimate_stop(&mut self,immediate:bool){
        let s=&mut self.psanimate;s.enabled=false;s.status[0]=0.0;
        if immediate{s.effective.fill(0.0);s.smoothed.clear();s.targets.clear();s.status[3]=0.0;s.status[4]=0.0;}
    }
    pub fn psanimate_lock(&mut self,on:bool){self.psanimate.external_lock=on;}
    pub fn psanimate_host_state(&mut self,locked:bool,reaction:bool){self.psanimate.host_lock=locked;self.psanimate.host_reaction=reaction;}
    pub fn psanimate_override_reactions(&mut self,on:bool)->Result<(),&'static str>{
        if on&&self.psanimate.config.mode!=PsBalanceMode::Developer{return Err("reaction override requires Developer mode")}
        self.psanimate.override_reactions=on;Ok(())
    }
    pub fn psanimate_status(&self)->[f32;8]{self.psanimate.status}
    pub fn psanimate_effective_weights(&self)->&[f32]{&self.psanimate.effective}
    pub(super) fn apply_psanimate(&mut self,held:&mut crate::ragdoll::Kept,dt:f32){
        if !self.psanimate.enabled&&self.psanimate.effective.iter().all(|&w|w==0.0){
            self.psanimate.status[0]=0.0;self.psanimate.status[3]=0.0;self.psanimate.status[4]=0.0;self.psanimate.status[7]=32.0;return;
        }
        let balancing=self.balancing()&&!self.fallen;let stepping=self.balance_steps().is_some_and(|(_,n)|n!=0);
        let native_reaction=self.protection_native_task_busy();let frames:Vec<_>=self.doll.frames().collect();
        let Some(ch)=self.ch.as_ref()else{return};let n=ch.eff.len();if frames.len()!=21||n==0{return}
        let up=(frames[12].translation-frames[0].translation).normalize_or(Vec3::Z);
        let (_,velocity)=self.doll.com();let spin=self.doll.vel(0).1.length();
        let demand=(((0.94-up.z)/0.35).clamp(0.0,1.0)*0.7+(velocity.with_z(0.0).length()/3.0).clamp(0.0,1.0)*0.25
            +(spin/5.0).clamp(0.0,1.0)*0.2+if stepping{0.5}else{0.0}).clamp(0.0,1.0);
        let legs=crate::nmrs::Character::mask("lb");let spine=crate::nmrs::Character::mask("us");
        let arms=[crate::nmrs::Character::mask("ul"),crate::nmrs::Character::mask("ur")];
        let turn_owns_spine=self.bodyturn_owns_spine();
        let s=&mut self.psanimate;s.age=(s.age+dt).min(1e6);s.effective.resize(n,0.0);s.weights.resize(n,1.0);
        let stale=s.config.timeout>0.0&&s.age>s.config.timeout;let locked=s.external_lock||s.host_lock;
        let reacting=(native_reaction||s.host_reaction)&&!s.override_reactions;
        let unsafe_stance=(self.fallen||!balancing||up.z<0.55)&&s.config.mode!=PsBalanceMode::Developer;
        let reason=(locked as u32)|((reacting as u32)<<1)|((stale as u32)<<2)|((unsafe_stance as u32)<<3)
            |(((s.targets.len()!=n) as u32)<<4)|(((!s.enabled) as u32)<<5);
        let active=s.enabled&&!stale&&s.targets.len()==n&&!unsafe_stance;
        let mut out=ch.clone();if s.smoothed.len()!=n{s.smoothed=ch.eff.iter().map(|e|if s.additive{[0.0;3]}else{e.desired}).collect();}
        let mut any=false;
        for i in 0..n{
            let joint=&ch.joints[i];if s.effective[i]==0.0{s.smoothed[i]=if s.additive{[0.0;3]}else{ch.eff[i].desired};}
            let gone=self.doll.gone&((1<<joint.child)|(1<<joint.parent))!=0;
            let constrained=self.doll.part_constrained(joint.child)||(0..2).any(|side|arms[side].contains(&i)&&self.doll.part_constrained(if side==0{16}else{20}));
            let protected=turn_owns_spine&&spine.contains(&i)||(0..2).any(|side|arms[side].contains(&i)&&self.protection_targets[side].is_some_and(|t|t.importance>0.015));
            let mut budget=1.0;
            if balancing{let reserved=legs.contains(&i)||spine.contains(&i);budget=match s.config.mode{
                PsBalanceMode::Adaptive=>if reserved{0.0}else{(1.0-demand).powi(2)},
                PsBalanceMode::BalancerPriority=>if reserved||stepping{0.0}else{0.65},
                PsBalanceMode::Developer=>if reserved{1.0-s.config.balance_influence}else{1.0-demand*s.config.balance_influence},
                // Idle never competes with steps; arms retain a larger pose budget than load-bearing joints.
                PsBalanceMode::SoftIdle=>if stepping{0.0}else if legs.contains(&i){0.12*(1.0-demand).powi(2)}else if spine.contains(&i){0.40*(1.0-demand).powi(2)}else{(1.0-demand).powi(2)},
            };}
            let target=if active{s.weights[i]*s.config.weight*budget}else{0.0};
            if locked||reacting||gone||constrained||protected||unsafe_stance||budget==0.0{s.effective[i]=0.0;}
            else{let duration=if target>s.effective[i]{s.config.blend_in}else{s.config.blend_out};
                s.effective[i]=ps_blend(s.effective[i],target,duration,dt).min(budget*s.config.weight*s.weights[i]);}
            let w=s.effective[i];if w<=0.0||s.targets.len()!=n{continue}any=true;let limits=ch.limits(i);
            for axis in 0..if joint.three{3}else{1}{
                let base=ch.eff[i].desired[axis];let input=s.targets[i][axis];
                let desired=(if s.additive{base+input}else{input}).clamp(limits[axis*2].min(limits[axis*2+1]),limits[axis*2].max(limits[axis*2+1]));
                let current=if s.additive{base+s.smoothed[i][axis]}else{s.smoothed[i][axis]};
                let next=current+(desired-current).clamp(-s.config.max_speed*dt,s.config.max_speed*dt);
                s.smoothed[i][axis]=if s.additive{next-base}else{next};out.eff[i].desired[axis]=base+(next-base)*w;
            }
            if s.config.stiffness>0.0{let e=&mut out.eff[i];
                let mut strength=s.config.stiffness*s.config.stiffness;let mut damping=2.0*s.config.stiffness*s.config.damping_ratio;
                let mut tone_w=w;
                if s.config.mode==PsBalanceMode::SoftIdle {
                    // Pose attraction and muscle tone are distinct: never stiffen the native drive.
                    strength=strength.min(e.strength);damping=damping.min(e.damping);
                    if !legs.contains(&i)&&!spine.contains(&i){tone_w=(w*1.25).min(1.0);}
                }
                e.strength+=(strength-e.strength)*tone_w;e.damping+=(damping-e.damping)*tone_w;}
        }
        s.status=[s.enabled as u8 as f32,s.config.mode as u8 as f32,balancing as u8 as f32,s.effective.iter().filter(|&&w|w>0.0001).count() as f32,
            s.effective.iter().copied().fold(0.0,f32::max),demand,s.age,reason as f32];
        if !any{return}
        let muscles=out.muscles(Muscle{target:self.zero[self.roles.pelvis],stiffness:0.0,damping:0.0});
        let rigid=out.rigid(dt,self.strength*self.short,self.most);
        for i in 0..n{let k=i+1;if s.effective[i]>0.0&&k<held.muscles.len()&&k<held.rigid.len(){held.muscles[k]=muscles[k];held.rigid[k]=rigid[k];}}
    }
}

