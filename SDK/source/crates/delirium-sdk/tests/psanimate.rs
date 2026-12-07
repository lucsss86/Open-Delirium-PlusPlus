use delirium::nm::{PsAnimateStableConfig,ps_blend};
#[test]fn blending_is_independent_of_update_frequency(){
    let ramp=|hz:u32|{let mut w=0.0;for _ in 0..hz{w=ps_blend(w,0.8,0.15,1.0/hz as f32);}w};
    assert!((ramp(30)-ramp(240)).abs()<2e-6);
}
#[test]fn release_converges_to_zero_without_overshoot(){
    let mut w=1.0;for _ in 0..600{let next=ps_blend(w,0.0,0.15,1.0/60.0);assert!(next>=0.0&&next<=w);w=next;}
    assert_eq!(w,0.0);assert_eq!(ps_blend(0.1,0.8,0.0,1.0/60.0),0.8);
}
#[test]fn invalid_configuration_is_rejected(){
    assert!(PsAnimateStableConfig::default().valid());
    for c in [PsAnimateStableConfig{stiffness:33.0,..Default::default()},PsAnimateStableConfig{timeout:-1.0,..Default::default()},
        PsAnimateStableConfig{weight:f32::NAN,..Default::default()},PsAnimateStableConfig{max_speed:0.0,..Default::default()}]{assert!(!c.valid());}
}
