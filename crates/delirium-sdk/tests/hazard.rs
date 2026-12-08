mod tests {
    use delirium::hazard::*;
    use delirium::prelude::*;
    fn impact()->Impact{Impact{id:1,position:Vec3::Y,normal:-Vec3::Y,velocity:-Vec3::Y,
        mass:20.0,time:0.25,speed:2.0,urgency:0.0,score:0.0}}
    #[test]fn support_rejects_floor_without_rejecting_wall(){
        let mut floor=impact();floor.position=Vec3::new(0.1,0.0,-0.2);
        assert_eq!(rank(floor,Vec3::ZERO,60.0,Some(Vec3::ZERO),1.0,Settings::default()).score,0.0);
        assert!(rank(impact(),Vec3::ZERO,60.0,Some(Vec3::ZERO),1.0,Settings::default()).score>0.0);
    }
    #[test]fn light_objects_rank_below_heavy_at_equal_time(){
        let mut light=impact();light.mass=0.1;
        assert!(rank(light,Vec3::ZERO,60.0,None,1.0,Settings::default()).score<rank(impact(),Vec3::ZERO,60.0,None,1.0,Settings::default()).score);
    }
    #[test]fn passive_requires_acceleration_and_filters_support_direction(){
        assert!(passive_score(Vec3::Y*0.5,Vec3::ZERO,Vec3::ZERO,Vec3::ZERO,Vec3::Z,1.0,0.5,true).is_none());
        assert!(passive_score(Vec3::Y*0.5,Vec3::ZERO,Vec3::Z*4.0,Vec3::ZERO,Vec3::Z,1.0,0.5,true).is_none());
        assert_eq!(passive_score(Vec3::Y*0.5,Vec3::ZERO,Vec3::X*4.0,Vec3::ZERO,Vec3::Z,1.0,0.5,true).unwrap().1,1.0);
    }
    #[test]fn opposed_imminent_impacts_are_unbraceable(){
        let a=impact();let mut b=a;b.position=-Vec3::Y;b.velocity=Vec3::Y;
        assert!(not_braceable(&[a,b],40.0));b.time=0.7;assert!(!not_braceable(&[a,b],40.0));
    }
    #[test]fn cushion_requests_keep_contact_and_do_not_chase_departing_objects(){
        let d=BraceDynamic::new(30.0,2.0,20.0,Vec3::ZERO,Vec3::Y*0.5,Vec3::Y,
            Vec3::ZERO,Vec3::ZERO,-Vec3::Y,0.7);
        let o=brace_control(d,Vec3::ZERO,Vec3::ZERO,Vec3::Y*0.5,Vec3::Y,-Vec3::Y*8.0,Vec3::ZERO,1.0,true,1.0).unwrap();
        assert!(o.cushion);assert_eq!(o.position,Vec3::Y*0.5);assert!(o.importance>0.0);
        assert!(brace_control(d,Vec3::ZERO,Vec3::ZERO,Vec3::Y*0.5,Vec3::Y,Vec3::Y,Vec3::ZERO,1.0,false,1.0).is_none());
    }
}
