//! Render-independent extraction of the existing 0.9.3 room quadruped runtime.
//! No RDR2 executable, archive loader or renderer is linked. Existing authored
//! farm fixtures and optional reconstructed RDR2 controller are retained.
pub mod horse;
pub mod rdr2frag;
pub mod gametask;
mod animal_fit {
    pub fn look(_:usize)->Option<()> { None }
    pub fn legs(_:usize)->(f32,bool) { (0.0,false) }
    pub fn object(_:usize)->bool { false }
}
