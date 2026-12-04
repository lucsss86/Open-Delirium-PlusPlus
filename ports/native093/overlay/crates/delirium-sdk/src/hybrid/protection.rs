//! Native ports of supplied Euphoria ArmPlacement, HeadAvoid and hazard/shield
//! decision math. Native Delirium owns IK, muscular drives and physical bodies.
//! Source provenance and unported boundaries are recorded in PROTECTION.md.
use delirium::prelude::*;

fn unit(v:Vec3)->Vec3{v.normalize_or_zero()}
#[derive(Clone,Copy,Default)]
pub struct PlacementState{pub in_range:bool}
#[derive(Clone,Copy)]
pub struct PlacementInput{
    pub target:Vec3,pub normal:Vec3,pub target_velocity:Vec3,pub importance:f32,
    pub shoulder:Vec3,pub chest:Vec3,pub forward:Vec3,pub up:Vec3,pub right:Vec3,
    pub hand:Vec3,pub hand_velocity:Vec3,pub palm_normal:Vec3,pub reach_base:Vec3,
    pub length:f32,pub max_extension:f32,pub normal_drive:f32,pub constrained:bool,
}
#[derive(Clone,Copy,Default,Debug)]
pub struct PlacementOutput{pub position:Vec3,pub normal:Vec3,pub velocity:Vec3,pub importance:f32,pub normal_weight:f32,pub wrist_reduction:f32,pub gravity:f32,pub drive_compensation:f32}

pub fn placement(s:&mut PlacementState,p:PlacementInput)->PlacementOutput{
    let mut out=PlacementOutput::default();
    if p.constrained||p.importance==0.0{return out}
    let mut shoulder_offset=p.shoulder-p.chest;
    shoulder_offset-=p.normal*p.normal.dot(shoulder_offset);
    let target=p.target+shoulder_offset;
    let distance_sq=1e-10+(p.shoulder-target).length_squared();
    let reach=if s.in_range{p.length*1.1}else{p.length/1.1};
    if distance_sq>reach*reach{return out}
    s.in_range=true;
    let behindness=unit(p.chest-target).dot(p.forward);
    let mut normal_offset=Vec3::ZERO;
    if behindness<=0.0{
        let rel=p.hand-target;let velocity=p.hand_velocity-p.target_velocity;
        let lateral=(rel-p.normal*rel.dot(p.normal)).length();
        let speed=(velocity-p.normal*velocity.dot(p.normal)).length();
        let push_unclamped=lateral*0.75+speed*0.0625-0.03;
        let distance=1e-10+(p.shoulder-target).length();
        let mut push=push_unclamped.clamp(0.0,distance*0.6)-0.03;
        let palm_dot=p.normal.dot(p.palm_normal);
        if palm_dot<0.0{push+=-palm_dot*0.2}
        normal_offset=p.normal*push;
    }
    let desired=target+normal_offset;
    let mut offset=desired-p.reach_base;
    let along=offset.dot(p.forward);let projection=p.length*0.3;
    if along<projection{
        let lateral=offset-p.forward*offset.dot(p.forward);let distance=lateral.length();
        let limit=-(along-projection);
        if distance<limit{offset+=unit(lateral)*(limit-distance)}
    }
    offset=offset.clamp_length_max(p.length*p.max_extension);
    out.position=p.reach_base+offset;out.normal=p.normal;out.velocity=p.target_velocity;
    let rel=out.position-p.chest;let sagittal=unit(rel-p.right*rel.dot(p.right));
    out.normal_weight=if behindness<0.0{1.0}else{sagittal.dot(p.up).abs().min(1.0)};
    out.importance=if behindness<0.0{p.importance}else{
        p.importance*(1.0-behindness.max(0.0)).min(sagittal.dot(p.up).abs()).min(1.0)};
    out.wrist_reduction=0.99*behindness.max(0.0);
    out.gravity=p.importance;out.drive_compensation=0.5*p.normal_drive*p.importance;
    out
}

#[derive(Clone,Copy,Default)]pub struct HeadAvoid{pub importance:f32}
pub fn head_avoid(s:&mut HeadAvoid,head:Vec3,target:Vec3,normal:Vec3,target_importance:f32,radius:f32,dt:f32)->(Vec3,f32){
    let old=s.importance;s.importance=target_importance;
    if s.importance<=old{
        s.importance=old+(s.importance-old)/(1.0+dt+0.5*dt*dt);
        if s.importance<0.05{return(Vec3::ZERO,0.0)}
    }
    let distance_to_edge=radius-(head-target).dot(normal);
    s.importance=(4.0*distance_to_edge*target_importance/radius).clamp(0.0,1.0);
    (normal*distance_to_edge,s.importance)
}

#[derive(Clone,Copy,Default)]pub struct HazardState{
    pub last_id:i32,pub last_time:f32,pub last_danger:f32,pub last_velocity:Vec3,pub last_impact:Vec3,pub urgent:bool,pub free_time:f32,
}
#[derive(Clone,Copy)]pub struct HazardInput{
    pub id:i32,pub impact:Vec3,pub centre:Vec3,pub velocity:Vec3,pub point_velocity:Vec3,
    pub protect_velocity:Vec3,pub body_velocity:Vec3,pub normal:Vec3,pub mass:f32,pub body_mass:f32,
    pub time:f32,pub danger:f32,pub impact_speed:f32,pub angular_speed:f32,pub chest:Vec3,pub up:Vec3,pub not_braceable:bool,
}
#[derive(Clone,Copy,Default,Debug)]pub struct HazardOutput{pub shield:f32,pub direction:Vec3,pub hazardousness:f32,pub time_to_impact:f32,pub incoming_velocity:f32,pub preparation_importance:f32}
pub fn hazard_response(s:&mut HazardState,p:HazardInput,dt:f32)->HazardOutput{
    let mut o=HazardOutput::default();
    if p.danger>0.0{
        if p.angular_speed>1.5*std::f32::consts::TAU{o.shield=1.0;o.direction=p.up}
        else if p.time<1.0{
            o.direction=unit(if p.velocity.length_squared()<0.25{p.impact}else{p.centre}-p.chest);
            let delta=(p.point_velocity-p.protect_velocity)*p.mass/(p.body_mass+p.mass);
            let noticeable=delta.length_squared()>0.25;
            if delta.length_squared()>49.0 || (p.not_braceable&&noticeable){o.shield=1.0}
            else if s.last_id==p.id && s.urgent && p.time<s.last_time{o.shield=1.0}
            else{
                let different_direction=s.last_danger==0.0||(p.impact-s.last_impact).length_squared()>1.0;
                let different_velocity=(s.last_velocity-p.velocity).length_squared()>0.25;
                s.urgent=different_velocity&&s.last_id!=p.id&&p.time<0.15&&noticeable&&different_direction;
                if s.urgent{o.shield=1.0}
            }
        }
        if p.mass>p.body_mass{
            let tangent=p.body_velocity-p.normal*p.body_velocity.dot(p.normal);
            if tangent.length()>6.0{o.shield=1.0;o.direction=unit(p.impact-p.chest)}
        }
        s.last_time=p.time;
        if o.shield<1.0{
            o.incoming_velocity=(p.protect_velocity-p.point_velocity).dot(unit(p.impact-p.chest)).max(0.0);
            o.preparation_importance=0.4/(0.4+p.time);
        }
    }
    if s.last_id!=p.id{s.last_impact=p.impact}s.last_id=p.id;s.last_danger=p.danger;
    // The supplied source initializes lastHazardVel but does not update it in
    // this module. Preserve that behavior instead of silently "fixing" parity.
    if p.danger>0.0&&p.impact_speed>0.1{o.hazardousness=1.0/(1.0+p.time)}
    if o.hazardousness>0.43{s.free_time=0.0}else{s.free_time+=dt}
    o.time_to_impact=if p.danger>0.0{p.time+0.0001}else{0.0};o
}

#[derive(Clone,Copy,Default)]pub struct ShieldManagement{pub timer:f32,pub yaw:f32}
#[derive(Clone,Copy,Default,Debug)]pub struct ShieldOutput{pub upper:f32,pub lower:f32,pub yaw:f32,pub angle:f32,pub drive_compensation:f32}
pub fn shield_management(s:&mut ShieldManagement,direction:Vec3,importance:f32,supported:bool,forward:Vec3,right:Vec3,up:Vec3,smooth_return:f32,dt:f32)->ShieldOutput{
    let mut o=ShieldOutput::default();let max=importance>0.99;
    if max||(s.timer!=0.0&&s.timer<smooth_return){
        if max{s.timer=0.0}s.timer+=dt;
        let previous=s.yaw;s.yaw=0.0;
        if max&&direction.dot(up).abs().clamp(-1.0,1.0).acos()>=std::f32::consts::PI/9.0{
            let away=unit(-direction+up*direction.dot(up));
            let mut yaw=forward.cross(away).dot(up).atan2(forward.dot(away));
            if (previous>0.0)!=(yaw>0.0)&&yaw.abs()>std::f32::consts::PI-10.0f32.to_radians(){yaw=-yaw}
            s.yaw=yaw;
        }
    }else{s.timer=0.0}
    if s.timer>0.0{
        let imp=if importance>=0.99{1.0}else{(1.0-s.timer/smooth_return).clamp(0.0,1.0)};
        o.upper=imp;o.lower=if supported{0.0}else{imp};o.drive_compensation=if supported{1.0}else{0.0};
        o.yaw=s.yaw;o.angle=direction.dot(right).atan2(direction.dot(forward));
    }o
}
