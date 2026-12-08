use delirium::nm::{BodyTurnConfig,bodyturn_wrap};
#[test]fn shortest_heading_crosses_pi_without_a_full_rotation(){
    let d=bodyturn_wrap(-3.13-3.13);assert!(d>0.0&&d<0.03);
    let d=bodyturn_wrap(3.13+3.13);assert!(d<0.0&&d> -0.03);
}
#[test]fn invalid_rate_acceleration_and_nan_are_rejected(){
    assert!(BodyTurnConfig::default().valid());
    for c in [BodyTurnConfig{max_rate:-1.0,..Default::default()},BodyTurnConfig{acceleration:0.0,..Default::default()},
        BodyTurnConfig{weight:f32::NAN,..Default::default()},BodyTurnConfig{upper_limit:2.0,..Default::default()}]{assert!(!c.valid());}
}
