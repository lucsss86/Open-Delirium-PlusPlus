//! Hazard selection and brace dynamics reconstructed from the supplied
//! Euphoria reference. Collision primitives are Delirium adapters, not PhysX.
use crate::prelude::*;
use crate::ragdoll::Obstacle;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub probe_radius:f32, pub prediction_time:f32, pub support_ignore_radius:f32,
    pub controlled_velocity:bool, pub ignore_vertical:f32,
}
impl Default for Settings {
    fn default()->Self { Self { probe_radius:0.5, prediction_time:1.0,
        support_ignore_radius:0.5, controlled_velocity:false, ignore_vertical:0.0 } }
}
#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub id:i32, pub position:Vec3, pub normal:Vec3, pub velocity:Vec3,
    pub mass:f32, pub time:f32, pub speed:f32, pub urgency:f32, pub score:f32,
}
// ImpactPredictor feedback: effective mass, controlled-velocity scaling and
// support-cylinder rejection. Reliability is supplied by the geometry adapter.
pub fn rank(mut hit:Impact, chest_velocity:Vec3, body_mass:f32,
    support:Option<Vec3>, reliability:f32, settings:Settings)->Impact {
    let mut scale=if settings.controlled_velocity {
        (hit.velocity-chest_velocity).length()/(hit.velocity.length()+1e-10)
    }else{1.0};
    if let Some(p)=support {
        let d=hit.position-p;
        let d=if d.z<0.0 { d.with_z(0.0) }else{d};
        scale*=((d.length()-settings.support_ignore_radius)/settings.support_ignore_radius).clamp(0.0,1.0);
    }
    hit.urgency=(settings.prediction_time/(1e-10+hit.time)).clamp(0.0,1.0)*scale;
    hit.score=scale*hit.mass/(body_mass+hit.mass)/(1e-10+hit.time*reliability);
    hit
}

/// Delirium geometry bridge: sweep against the box's triangulated surface.
/// Unlike an expanded AABB, this retains rounded sphere/edge/corner contact.
/// Translation is included; angular motion and acceleration are not predicted.
pub fn box_impact(o:&Obstacle, chest:Vec3, chest_velocity:Vec3,radius:f32,horizon:f32)->Option<Impact>{
    let inv=o.rot.inverse();
    let from=inv*(chest-o.at);
    let v=inv*(chest_velocity-o.vel);
    let speed=v.length();
    if speed<1e-6{return None}
    let h=o.half;
    let p=[Vec3::new(-h.x,-h.y,-h.z),Vec3::new(h.x,-h.y,-h.z),
        Vec3::new(h.x,h.y,-h.z),Vec3::new(-h.x,h.y,-h.z),
        Vec3::new(-h.x,-h.y,h.z),Vec3::new(h.x,-h.y,h.z),
        Vec3::new(h.x,h.y,h.z),Vec3::new(-h.x,h.y,h.z)];
    let indices=[[0,2,1],[0,3,2],[4,5,6],[4,6,7],[0,1,5],[0,5,4],
        [1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,0,4],[3,4,7]];
    let tris=indices.map(|i|i.map(|k|p[k]));
    let (distance,n)=crate::collision::sphere_sweep(&tris,from,v/speed,radius,speed*horizon)?;
    let time=distance/speed;
    let normal=o.rot*n;
    let position=chest+chest_velocity*time-normal*radius;
    let velocity=o.vel+o.spin.cross(position-(o.com+o.vel*time));
    Some(Impact{id:o.id,position,normal,velocity,
        mass:if o.inv_mass>0.0{1.0/o.inv_mass}else{1e10},time,
        speed:(chest_velocity-velocity).dot(-normal).max(0.0),urgency:0.0,score:0.0})
}

pub fn nearest_on_box(o:&Obstacle,point:Vec3)->Vec3{
    let local=o.rot.inverse()*(point-o.at);
    let mut q=local.clamp(-o.half,o.half);
    if local.abs().cmple(o.half).all(){
        let d=o.half-local.abs();
        let axis=if d.x<d.y&&d.x<d.z{0}else if d.y<d.z{1}else{2};
        q[axis]=o.half[axis]*if local[axis]<0.0{-1.0}else{1.0};
    }
    o.at+o.rot*q
}

/// The source's two imminent, significant, differently directed impacts rule.
pub fn not_braceable(hits:&[Impact],total_mass:f32)->bool{
    let mut significant:Vec<_>=hits.iter().filter(|h|h.speed*h.mass/(total_mass+h.mass)>0.5).collect();
    significant.sort_by(|a,b|a.time.total_cmp(&b.time));
    if significant.len()<2{return false}
    let (a,b)=(significant[0],significant[1]);
    a.time<0.5&&b.time-a.time<0.15
        &&a.velocity.normalize_or_zero().dot(b.velocity.normalize_or_zero())<std::f32::consts::FRAC_1_SQRT_2
        &&a.position.distance_squared(b.position)>1.0
}

/// ImpactPredictor possibleFutureHazard: acceleration near the chest, not
/// distance alone. Inputs are already expressed in standard character units.
pub fn passive_score(point:Vec3,chest:Vec3,patch_acc:Vec3,chest_acc:Vec3,lean:Vec3,
    tracking_radius:f32,sensitivity:f32,reliable:bool)->Option<(f32,f32)>{
    let distance=(point-chest).length_squared();
    if distance+1e-10>=tracking_radius*tracking_radius||distance<=1e-10{return None}
    let acc=patch_acc-lean*patch_acc.dot(lean).max(0.0);
    let protect=chest_acc-lean*chest_acc.dot(lean).min(0.0);
    let square=acc.length_squared()+(protect.length_squared()-0.25).max(0.0);
    if square<=0.0{return None}
    let scale=distance*if reliable{1.0}else{3.0};
    Some((square/scale,(square.sqrt()*sensitivity*sensitivity).min(1.0)))
}

#[derive(Clone,Copy,Debug)]
pub struct BraceDynamic {
    pub base_mass:f32,pub limb_mass:f32,pub hazard_mass:f32,
    pub min_reach:f32,pub max_reach:f32,
    pub p0:Vec3,pub ph:Vec3,pub v0:Vec3,pub vh:Vec3,
}
impl BraceDynamic {
    pub fn new(base_mass:f32,limb_mass:f32,hazard_mass:f32,
        base:Vec3,hand:Vec3,hazard:Vec3,base_vel:Vec3,hand_vel:Vec3,hazard_vel:Vec3,length:f32)->Self{
        let com=(base*base_mass+hand*limb_mass)/(base_mass+limb_mass);
        let vel=(base_vel*base_mass+hand_vel*limb_mass)/(base_mass+limb_mass);
        Self{base_mass,limb_mass,hazard_mass,min_reach:length*0.2,max_reach:length,
            p0:hand-com,ph:hazard-com,v0:hand_vel-vel,vh:hazard_vel-vel}
    }
    pub fn distance_scale(&self)->f32{self.base_mass/(self.limb_mass+self.base_mass)}
    pub fn stiffness_scale(&self)->f32{
        (1.0+self.base_mass*self.hazard_mass/(self.limb_mass*(self.hazard_mass+self.base_mass+self.limb_mass))).sqrt()
    }
    pub fn control_mass(&self)->f32{self.base_mass*self.limb_mass/(self.base_mass+self.limb_mass)}
    pub fn impact_mass(&self)->f32{self.base_mass*self.hazard_mass/(self.base_mass+self.hazard_mass)}
    fn best(&self,dir:Vec3,mc:f32,vsqr:f32,sign:f32,va:Vec3)->f32{
        let (ph,vh)=(self.ph.dot(dir),self.vh.dot(dir));
        let av=2.0*va+self.v0-3.0*self.vh;
        let bv=-3.0*(self.ph-self.p0);
        let grad=av.length();let min=av.dot(bv)/av.length_squared();
        let a=sign*grad;let height=-bv.length()+grad*min;let b=height-sign*grad*min;
        let aa=mc*vsqr/2.0+2.0*self.limb_mass*a*vh;
        let bb=2.0*self.limb_mass*(a*ph+b*vh);let cc=2.0*self.limb_mass*b*ph;
        let discriminant=bb*bb-4.0*aa*cc;
        if discriminant<0.0{return 0.0}
        if bb<0.0{(-bb+discriminant.sqrt())/(2.0*aa)}else{2.0*cc/(-bb-discriminant.sqrt())}
    }
    /// Original finite-domain intercept solve. The adapter must reject
    /// stationary/degenerate input before using its output as a force target.
    pub fn intercept_time(&self,dir:Vec3,intercept_vel:Vec3)->f32{
        let (m,mb,mh)=(self.limb_mass,self.base_mass,self.hazard_mass);
        let (ph,vh,va)=(self.ph.dot(dir),self.vh.dot(dir),intercept_vel.dot(dir));
        let mc=(m+mh)*mb/(m+mh+mb);
        let vsqr=self.distance_scale()*((m*va+mh*vh)/(m+mh)+m*va/mb).powi(2);
        let mut t=self.best(dir,mc,vsqr,1.0,intercept_vel);
        if t<=0.0||t> -ph/vh{t=self.best(dir,mc,vsqr,-1.0,intercept_vel)}
        if t<=0.0||t> -ph/vh{t=0.0}
        if ph+vh*t>self.max_reach*self.distance_scale()&&vh<0.0{
            return(self.max_reach*self.distance_scale()-ph)/vh;
        }
        let max=(self.min_reach+self.p0.dot(dir)*(self.distance_scale()-1.0)-ph)/vh;
        if t>max{t=max.max(0.0)}t
    }
}

/// ArmBrace protect-point correction and feet-first hysteresis. Geometry
/// projection and Delirium's muscular IK adapter follow this calculation.
pub fn arm_place(doing:&mut bool,hazard:Vec3,normal:Vec3,shoulder:Vec3,chest:Vec3,com:Vec3,right:Vec3,protect:Vec3,root_up:Vec3,root_forward:Vec3)->Option<Vec3>{
    let shoulder_offset=shoulder-chest;
    let mut place=hazard+shoulder_offset;
    let behind=(chest-hazard).normalize_or_zero().dot(root_forward);
    let drop=(0.5+behind*2.0).clamp(0.0,1.0);
    place-=drop*0.35*(root_up-0.15*root_forward);
    place+=shoulder_offset*drop*2.0;
    let axis=chest-com;let length=axis.length();let up=axis.normalize_or_zero();
    let forward=up.cross(right);let pelvis=up+forward*0.5;
    let lift=length*(pelvis.dot(normal)+0.5*forward.length()).clamp(0.0,0.4);
    place+=normal.cross(right)*lift;
    let direction=(place-protect).normalize_or_zero();
    let angle=direction.cross(up).length()*if *doing{1.3}else{0.7};
    if angle.abs()<0.45&&pelvis.dot(direction)<0.0{*doing=false;None}else{*doing=true;Some(place)}
}

/// ProcessRequest result: output importance and stiffness scale. The runtime's
/// default normal/minimum stiffness are 16 and 4 respectively.
pub fn process_request(importance:f32,imminence:f32,stiffness:f32,min:f32,max:f32)->(f32,f32){
    let accrued=(1.0-importance)/(importance+1e-10);
    let urgency=6.0f32.sqrt()*imminence/(1e-10+stiffness*0.5);
    let scale=urgency.max(1.0).min(max/stiffness);
    if urgency*stiffness*0.5<=min{return(0.0,scale)}
    let local=urgency.min(1.0);
    (local*local/(accrued+local+1e-10),scale)
}

#[derive(Clone,Copy,Debug)]
pub struct BraceControl{pub position:Vec3,pub velocity:Vec3,pub importance:f32,
    pub stiffness:f32,pub damping_ratio:f32,pub time:f32,pub cushion:bool,pub root_shift:Vec3}
/// Arm branch of applyBraceDynamic. Root shift is exported for diagnostics;
/// Delirium keeps root ownership with the balancing controller.
pub fn brace_control(dynamic:BraceDynamic,protect:Vec3,protect_vel:Vec3,hand:Vec3,
    hazard:Vec3,hazard_vel:Vec3,shoulder:Vec3,importance:f32,contact:bool,max_extension:f32)->Option<BraceControl>{
    let delta=hazard-protect;let reach=delta.normalize_or_zero();
    let relative=(protect_vel-hazard_vel).dot(reach);
    if relative<=0.0{return None}
    let (time,imminence,stiffness,ratio,position,velocity,root_shift)=if contact {
        let imminence=relative/(3.0*delta.length().max(dynamic.min_reach));
        let reduction=1.0/dynamic.stiffness_scale();
        let to_end=hand-protect;let up=(hazard_vel-protect_vel).normalize_or_zero();
        (0.0,imminence,16.0*reduction,1.0,hand,protect_vel,to_end-up*to_end.dot(up))
    }else{
        let time=dynamic.intercept_time(reach,Vec3::ZERO);
        if !time.is_finite()||time<0.001{return None}
        let target=hazard+hazard_vel*time;
        let clamp=if max_extension<1.0{dynamic.max_reach}else{dynamic.max_reach*100.0};
        (time,1.0/time,16.0,0.8,shoulder+(target-shoulder).clamp_length_max(clamp),Vec3::ZERO,Vec3::ZERO)
    };
    let reduction=if contact{1.0/dynamic.stiffness_scale()}else{1.0};
    let (weight,scale)=process_request(1.0,imminence,stiffness,4.0*reduction,32.0*importance);
    if weight<=0.0{return None}
    Some(BraceControl{position,velocity,importance:weight,stiffness:16.0*scale,
        damping_ratio:ratio,time,cushion:contact,root_shift})
}


