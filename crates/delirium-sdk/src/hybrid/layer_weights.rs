//! Native binding surface for authored layered behaviour containers.
//! All-one weights preserve the pre-existing network policy exactly.
pub(crate) const STATES:usize=5;
pub(crate) const LANES:usize=9;
pub(crate) const SIZE:usize=STATES*LANES;
pub(crate) const ATTENTION:usize=0;
pub(crate) const PLACE_LEFT:usize=1;
pub(crate) const PLACE_RIGHT:usize=2;
pub(crate) const BRACE_LEFT:usize=3;
pub(crate) const BRACE_RIGHT:usize=4;
pub(crate) const SHIELD:usize=5;
pub(crate) const RECOVERY:usize=6;
pub(crate) const WINDMILL:usize=7;
pub(crate) const LEDGE:usize=8;

#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) struct LayerWeights([f32;SIZE]);
impl Default for LayerWeights { fn default()->Self {Self([1.0;SIZE])} }
impl LayerWeights {
    pub(crate) fn parse(values:&[f32])->Option<Self> {
        if (values.len()!=SIZE && values.len()!=35) || values.iter().any(|v|!v.is_finite()||!(0.0..=1.0).contains(v)){return None}
        if values.len()==35 {
            let mut next=[1.0;SIZE];
            for (i,row) in values.chunks_exact(7).enumerate(){next[i*LANES..i*LANES+7].copy_from_slice(row);}
            Some(Self(next))
        }else{Some(Self(values.try_into().ok()?))}
    }
    pub(crate) fn state(&self,state:usize)->[f32;LANES] {
        self.0[state.min(STATES-1)*LANES..(state.min(STATES-1)+1)*LANES].try_into().unwrap()
    }
}
/// Smooth continuous lane changes while retaining immediate authored zero gates.
pub(crate) fn transition(current:[f32;LANES],target:[f32;LANES],dt:f32)->[f32;LANES] {
    std::array::from_fn(|i| {
        if target[i]==0.0 || i==RECOVERY || i==LEDGE {return target[i]}
        let rate=if target[i]>current[i]{14.0}else{6.0};
        current[i]+(target[i]-current[i])*(1.0-(-rate*dt.max(0.0)).exp())
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn transition_preserves_hard_gates(){let mut target=[0.5;LANES];target[BRACE_LEFT]=0.0;let x=transition([1.0;LANES],target,0.016);assert_eq!(x[BRACE_LEFT],0.0);assert_eq!(x[RECOVERY],0.5);assert_eq!(x[LEDGE],0.5);assert!(x[BRACE_RIGHT]>0.5&&x[BRACE_RIGHT]<1.0);}
    #[test] fn transition_identity(){assert_eq!(transition([1.0;LANES],[1.0;LANES],0.016),[1.0;LANES]);}
    #[test] fn defaults_are_identity(){for s in 0..STATES{assert_eq!(LayerWeights::default().state(s),[1.0;LANES]);}}
    #[test] fn validation_is_atomic(){let mut x=[1.0;SIZE];x[2]=f32::NAN;assert!(LayerWeights::parse(&x).is_none());x[2]=-0.1;assert!(LayerWeights::parse(&x).is_none());x[2]=1.1;assert!(LayerWeights::parse(&x).is_none());assert!(LayerWeights::parse(&x[..SIZE-1]).is_none());}
    #[test] fn state_and_limb_are_independent(){let mut x=[1.0;SIZE];x[LANES+BRACE_LEFT]=0.25;let a=LayerWeights::parse(&x).unwrap();assert_eq!(a.state(1)[BRACE_LEFT],0.25);assert_eq!(a.state(1)[BRACE_RIGHT],1.0);assert_eq!(a.state(0),[1.0;LANES]);}
}
