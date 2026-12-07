//! Authored balanced heading controller, using native DBM pelvis control and
//! native muscle targets. Never writes physical transforms.
use super::*;
#[derive(Clone,Copy,Debug)]
pub struct BodyTurnConfig{pub upper_only:bool,pub max_rate:f32,pub acceleration:f32,pub weight:f32,
    pub upper_limit:f32,pub stiffness:f32,pub damping:f32,pub timeout:f32}
impl Default for BodyTurnConfig{fn default()->Self{Self{upper_only:false,max_rate:0.6,acceleration:1.2,
    weight:1.0,upper_limit:0.5,stiffness:12.0,damping:1.5,timeout:0.5}}}
impl BodyTurnConfig{pub fn valid(&self)->bool{[self.max_rate,self.acceleration,self.weight,self.upper_limit,self.stiffness,self.damping,self.timeout].iter().all(|x|x.is_finite())
    &&self.max_rate>0.0&&self.max_rate<=2.0&&self.acceleration>0.0&&self.acceleration<=8.0&&(0.0..=1.0).contains(&self.weight)
    &&(0.0..=0.8).contains(&self.upper_limit)&&(1.0..=24.0).contains(&self.stiffness)&&(0.5..=3.0).contains(&self.damping)&&(0.0..=60.0).contains(&self.timeout)}}
#[derive(Default)]pub(super) struct BodyTurn{config:BodyTurnConfig,enabled:bool,target:Option<f32>,command:Option<f32>,anchor:Option<f32>,rate:f32,upper_rate:f32,age:f32,
    locked:bool,host_lock:bool,weight:f32,actual:f32,upper:f32,saved:Option<(bool,Vec3)>,written:Vec3,
    foot_owned:bool,foot_written:[f32;2],status:[f32;8]}
pub fn bodyturn_wrap(x:f32)->f32{x.sin().atan2(x.cos())}
impl Agent{
    pub fn bodyturn_configure(&mut self,c:BodyTurnConfig)->Result<(),&'static str>{
        if !c.valid(){return Err("invalid BodyTurn configuration")}
        if self.doll.frames().count()!=21||self.ch.is_none(){return Err("BodyTurn requires native Fred effectors")}
        if self.bodyturn.config.upper_only!=c.upper_only||!self.bodyturn.enabled||(self.bodyturn.config.weight==0.0&&c.weight>0.0){self.bodyturn.command=None;self.bodyturn.anchor=None;self.bodyturn.rate=0.0;self.bodyturn.upper=0.0;self.bodyturn.upper_rate=0.0;}
        self.doll.wake();self.bodyturn.config=c;self.bodyturn.enabled=true;self.bodyturn.status[0]=1.0;Ok(())
    }
    pub fn bodyturn_direction(&mut self,d:Vec3)->Result<(),&'static str>{
        if !d.is_finite()||d.with_z(0.0).length_squared()<1e-8{return Err("BodyTurn needs a nonzero planar direction")}
        self.doll.wake();let d=d.with_z(0.0);let d=(d/d.abs().max_element()).normalize();self.bodyturn.target=Some((-d.x).atan2(d.y));self.bodyturn.age=0.0;Ok(())
    }
    pub fn bodyturn_stop(&mut self){let s=&mut self.bodyturn;s.enabled=false;s.status[0]=0.0;s.weight=0.0;s.rate=0.0;s.command=None;s.anchor=None;s.upper=0.0;s.upper_rate=0.0;s.status[4]=0.0;s.status[5]=0.0;}
    pub fn bodyturn_lock(&mut self,on:bool){self.bodyturn.locked=on;}
    pub fn bodyturn_host_lock(&mut self,on:bool){self.bodyturn.host_lock=on;}
    pub fn bodyturn_status(&self)->[f32;8]{self.bodyturn.status}
    pub fn bodyturn_owns_spine(&self)->bool{self.bodyturn.enabled&&self.bodyturn.config.weight>0.0&&self.bodyturn.weight>0.001&&self.bodyturn.upper.abs()>0.001}
    pub(super) fn bodyturn_prepare(&mut self,build:&Build,dt:f32){
        if let Some(dbm)=self.balance.as_mut().and_then(|b|b.dbm.as_mut()){dbm.turn_yaw=None;}
        if !self.bodyturn.enabled{self.bodyturn_release_feet(build);self.bodyturn.status[0]=0.0;return}
        let balanced=self.balancing()&&!self.fallen;let reacting=self.protection_native_task_busy()||self.nm_twist.active;
        let frames:Vec<_>=self.doll.frames().collect();if frames.len()!=21{return}
        let q=frames[0].rotation*self.pelvis_up.inverse();let f=(q*Vec3::Y).with_z(0.0).normalize_or(Vec3::Y);
        let actual=(-f.x).atan2(f.y);let up=(frames[12].translation-frames[0].translation).normalize_or(Vec3::Z);
        let (_,vel)=self.doll.com();let spin=self.doll.vel(0).1.length();
        let constrained=self.doll.part_constrained(0)||(self.doll.part_constrained(3)||self.doll.part_constrained(6));
        let has_dbm=self.balance.as_ref().is_some_and(|b|b.dbm.is_some());
        let s=&mut self.bodyturn;s.anchor.get_or_insert(actual);s.age=(s.age+dt).min(1e6);s.actual=actual;
        let stale=s.config.timeout>0.0&&s.age>s.config.timeout;
        let reason=if s.locked||s.host_lock{1}else if reacting{2}else if !balanced||up.z<0.7||(!s.config.upper_only&&(!has_dbm||constrained)){4}else if stale{8}else if s.target.is_none(){16}else{0};
        if reason!=0{s.weight=0.0;s.rate=0.0;s.command=None;s.anchor=None;s.upper=0.0;s.upper_rate=0.0;}
        else{
            let target=s.target.unwrap();let error=bodyturn_wrap(target-actual);
            let budget=(1.0-((0.94-up.z).max(0.0)*2.0+vel.with_z(0.0).length()*0.08+spin*0.05)).clamp(0.0,1.0);
            s.weight=s.config.weight*budget;
            let command=s.command.get_or_insert(actual);
            let remaining=bodyturn_wrap(target-*command);
            let desired=(remaining*2.0).clamp(-s.config.max_rate,s.config.max_rate)*budget;
            s.rate+=(desired-s.rate).clamp(-s.config.acceleration*dt,s.config.acceleration*dt);
            *command=bodyturn_wrap(*command+s.rate*dt);
            // Keep a lagging physical body within a conservative heading lead.
            *command=bodyturn_wrap(actual+bodyturn_wrap(*command-actual).clamp(-0.25,0.25));
            let upper_target=error.clamp(-s.config.upper_limit,s.config.upper_limit);
            let upper_speed=((upper_target-s.upper)*2.0).clamp(-s.config.max_rate,s.config.max_rate)*budget;
            s.upper_rate+=(upper_speed-s.upper_rate).clamp(-s.config.acceleration*dt,s.config.acceleration*dt);
            s.upper=(s.upper+s.upper_rate*dt).clamp(-s.config.upper_limit,s.config.upper_limit);
            if !s.config.upper_only&&s.weight>0.001{if let Some(dbm)=self.balance.as_mut().and_then(|b|b.dbm.as_mut()){
                s.saved=Some((dbm.pv.fixed_vel,dbm.pv.vel));
                let requested=actual+bodyturn_wrap(*command-actual)*s.weight;
                s.written=Vec3::new(-requested.sin(),requested.cos(),0.0);dbm.pv.fixed_vel=true;dbm.pv.vel=s.written;
                if error.abs()>0.12 {dbm.turn_yaw=Some(requested);}
            }}
        }
        s.status=[1.0,s.target.unwrap_or(actual),actual,bodyturn_wrap(s.target.unwrap_or(actual)-actual),if s.config.upper_only{s.upper_rate}else{s.rate},s.weight,balanced as u8 as f32,reason as f32];
        let lead=bodyturn_wrap(s.command.unwrap_or(actual)-actual)*s.weight;
        let steer=reason==0&&!s.config.upper_only&&s.weight>0.001;
        if steer{self.facing=Quat::from_rotation_z(actual);self.bodyturn_steer_feet(build,lead);}else{self.bodyturn_release_feet(build);}
    }
    fn bodyturn_steer_feet(&mut self,build:&Build,lead:f32){
        let Some(ch)=self.ch.as_ref()else{return};let frames:Vec<_>=self.doll.frames().collect();
        let snap=ch.clone();let body=crate::nmdbm::Body{ch:&snap,build,doll:&self.doll,frames:&frames};
        let mut reference=ch.foot_yaw;
        for i in 0..2{let k=ch.joints[(*crate::nmrs::ANKLE())[i]].child;
            if self.doll.part_constrained(k){continue}
            if self.balance.as_ref().and_then(|b|b.dbm.as_ref()).is_some_and(|d|d.f.stepping!=i as u32+1){continue}
            let c=body.part(k).m.c;
            reference[i]=bodyturn_wrap(crate::nmdbm::atan2(c.x,c.y)+lead);}
        self.ch.as_mut().unwrap().foot_yaw=reference;self.bodyturn.foot_written=reference;self.bodyturn.foot_owned=true;
    }
    fn bodyturn_release_feet(&mut self,build:&Build){
        if !self.bodyturn.foot_owned{return}
        let Some(ch)=self.ch.as_ref()else{self.bodyturn.foot_owned=false;return};
        let previous=ch.foot_yaw;let written=self.bodyturn.foot_written;
        self.bodyturn_steer_feet(build,0.0);
        let current=self.ch.as_mut().unwrap();
        for i in 0..2{if previous[i]!=written[i]{current.foot_yaw[i]=previous[i];}}
        self.bodyturn.foot_owned=false;
    }
    pub(super) fn bodyturn_finish(&mut self){
        let s=&mut self.bodyturn;if let Some(old)=s.saved.take(){if let Some(d)=self.balance.as_mut().and_then(|b|b.dbm.as_mut()){
            if d.pv.fixed_vel&&d.pv.vel==s.written{(d.pv.fixed_vel,d.pv.vel)=old;}
        }}
    }
    pub(super) fn apply_bodyturn(&mut self,held:&mut crate::ragdoll::Kept,build:&Build,dt:f32){
        if self.bodyturn.locked||self.bodyturn.host_lock||self.bodyturn.config.weight==0.0||self.fallen||!self.balancing()||self.protection_native_task_busy()||self.nm_twist.active{self.bodyturn.weight=0.0;return;}
        let s=&mut self.bodyturn;if s.weight<=0.001{return}
        // Authored yaw-only physical servo; no pitch/roll/positional support.
        let goal=if s.config.upper_only{s.anchor.unwrap_or(s.actual)}else{s.command.unwrap_or(s.actual)};
        let error=bodyturn_wrap(goal-s.actual);let spin=self.doll.vel(0).1.z;let mass=self.doll.mass();
        let rate=if s.config.upper_only{0.0}else{s.rate};
        let torque=(mass*4.0*error+mass*0.7*(rate-spin)).clamp(-mass*1.5,mass*1.5)*s.weight;
        held.torque.resize(held.torque.len().max(1),Vec3::ZERO);if !self.doll.part_constrained(0){held.torque[0]+=Vec3::Z*torque;}
        let Some(ch)=self.ch.as_ref()else{return};let mut out=ch.clone();let frames:Vec<_>=self.doll.frames().collect();
        let angles:Vec<_>=ch.eff.iter().map(|e|e.desired).collect();
        let mut pose=ch.pose(build,frames[0],&angles);
        let spine=if s.upper.abs()>0.001{crate::nmrs::Character::mask("us")}else{vec![]};
        // Rotate desired world orientations progressively along the spine.
        // Only the converted joint motor requests enter the solver.
        for (k,p) in pose.iter_mut().enumerate(){
            let fraction=spine.iter().filter(|&&j|ch.joints[j].child<=k).count() as f32/spine.len().max(1) as f32;
            p.rotation=Quat::from_rotation_z(s.upper*fraction)*p.rotation;
        }
        let rows=crate::nmrs::incoming_rows(&build.links,&pose);
        for &i in &spine{let target=ch.incoming_angle(i,&rows);for axis in 0..3{out.eff[i].desired[axis]=ch.eff[i].desired[axis]+(target[axis]-ch.eff[i].desired[axis])*s.weight;}
            out.eff[i].strength=ch.eff[i].strength+(s.config.stiffness*s.config.stiffness-ch.eff[i].strength)*s.weight;
            out.eff[i].damping=ch.eff[i].damping+(2.0*s.config.stiffness*s.config.damping-ch.eff[i].damping)*s.weight;}
        let hips=(*crate::nmrs::HIP()).to_vec();
        let mut pose=ch.pose(build,frames[0],&angles);
        let turn=Quat::from_rotation_z(error);
        for (k,p) in pose.iter_mut().enumerate(){if k==0||k>=7{p.rotation=turn*p.rotation;}}
        let rows=crate::nmrs::incoming_rows(&build.links,&pose);
        for &i in &hips{let target=ch.incoming_angle(i,&rows);for axis in 0..3{out.eff[i].desired[axis]=ch.eff[i].desired[axis]+(target[axis]-ch.eff[i].desired[axis])*s.weight;}}
        let mut baseline=ch.clone();let base_muscles=baseline.muscles(Muscle{target:self.zero[self.roles.pelvis],stiffness:0.0,damping:0.0});let base_rigid=baseline.rigid(dt,self.strength*self.short,self.most);
        let muscles=out.muscles(Muscle{target:self.zero[self.roles.pelvis],stiffness:0.0,damping:0.0});let rigid=out.rigid(dt,self.strength*self.short,self.most);
        for i in spine.into_iter().chain(hips.iter().copied()){let k=i+1;let j=&ch.joints[i];
            if self.doll.gone&((1<<j.child)|(1<<j.parent))==0&&!self.doll.part_constrained(j.child)&&k<held.muscles.len()&&k<held.rigid.len(){if hips.contains(&i){
                    let delta=muscles[k].target*base_muscles[k].target.inverse();
                    held.muscles[k].target=(delta*held.muscles[k].target).normalize();
                    for axis in 0..3{held.rigid[k].target[axis]+=rigid[k].target[axis]-base_rigid[k].target[axis];}
                    held.rigid[k].desired+=rigid[k].desired-base_rigid[k].desired;
                }else{held.muscles[k]=muscles[k];held.rigid[k]=rigid[k];}}}
    }
}
