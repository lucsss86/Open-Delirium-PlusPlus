//! No-game SDK access to the upstream room's existing quadruped controllers.
use super::*;
use delirium::animals::{horse::Horse,rdr2frag};
pub struct NmAnimal { horse:Horse, units:Units, bank:f32 }

#[unsafe(no_mangle)] pub extern "C" fn nm_animal_count()->i32{rdr2frag::ANIMALS.len() as i32}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_name(index:i32,buf:*mut c_char,len:i32)->i32{
    let Some(a)=rdr2frag::ANIMALS.get(index as usize)else{return fail(NM_E_ARG,"invalid animal index")};
    unsafe{put(a.0,buf,len)}
}
/// Existing authored farm fixture; controller 0 = upstream authored quadruped,
/// 1 = existing partially reconstructed RDR2 quadruped. Neither is full parity.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_create(w:*const NmWorld,index:i32,position:*const f32,facing:f32,controller:i32)->*mut NmAnimal{
    let Some(w)=(unsafe{w.as_ref()})else{fail(NM_E_ARG,"null world");return std::ptr::null_mut()};
    let Some((_,fragment))=rdr2frag::ANIMALS.get(index as usize)else{fail(NM_E_ARG,"invalid animal index");return std::ptr::null_mut()};
    if position.is_null()||!facing.is_finite()||!(0..=1).contains(&controller){fail(NM_E_ARG,"invalid animal arguments");return std::ptr::null_mut()}
    let p=unsafe{std::slice::from_raw_parts(position,3)};
    if !p.iter().all(|v|v.is_finite()){fail(NM_E_ARG,"invalid animal position");return std::ptr::null_mut()}
    let result=rdr2frag::Frag::from_text(fragment).and_then(|f|Horse::new(rdr2frag::BUILT_IN_XML,f,Vec3::from_slice(p)/w.2.len(),facing));
    match result{
        Ok(mut horse)=>{horse.animal=index as usize;horse.rdr2=controller==1;horse.hold=false;
            Box::into_raw(Box::new(NmAnimal{horse,units:w.2,bank:0.0}))},
        Err(e)=>{fail(NM_E_STATE,e);std::ptr::null_mut()}
    }
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_destroy(a:*mut NmAnimal){
    if !a.is_null(){drop(unsafe{Box::from_raw(a)})}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_step(a:*mut NmAnimal,w:*const NmWorld,dt:f32)->i32{
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    let Some(w)=(unsafe{w.as_ref()})else{return fail(NM_E_ARG,"null world")};
    if !dt.is_finite()||!(0.0..=0.25).contains(&dt){return fail(NM_E_ARG,"animal dt outside 0..0.25")}
    if a.units.len()!=w.2.len()||a.units.time()!=w.2.time()||a.units.mass()!=w.2.mass(){return fail(NM_E_ARG,"animal and world scales differ")}
    let capsules:Vec<_>=w.3.lock().unwrap_or_else(|e|e.into_inner()).1.iter().flat_map(|e|e.2.iter().copied()).collect();
    a.bank+=dt/a.units.time();
    while a.bank>=1.0/60.0-1e-6{
        a.horse.step(&w.0,1.0/60.0,&w.1,&capsules);a.bank-=1.0/60.0;
    }0
}
/// Native part frames, seven floats per part: world xyz and quaternion xyzw.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_frames(a:*const NmAnimal,out:*mut f32,len:i32)->i32{
    let Some(a)=(unsafe{a.as_ref()})else{return fail(NM_E_ARG,"null animal")};
    let needed=a.horse.build.parts.len()*7;
    if out.is_null(){return needed as i32}
    if len<needed as i32{return fail(NM_E_ARG,"animal frame buffer too short")}
    for (i,t) in a.horse.doll.frames().enumerate(){
        let p=t.translation*a.units.len();let q=t.rotation;
        let row=[p.x,p.y,p.z,q.x,q.y,q.z,q.w];
        unsafe{std::ptr::copy_nonoverlapping(row.as_ptr(),out.add(i*7),7)};
    }needed as i32
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_hit(a:*mut NmAnimal,part:i32,position:*const f32,impulse:*const f32,damage:f32)->i32{
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    if part<0||part as usize>=a.horse.build.parts.len()||position.is_null()||impulse.is_null()||!damage.is_finite()||damage<0.0{
        return fail(NM_E_ARG,"invalid animal hit")
    }
    let p=unsafe{std::slice::from_raw_parts(position,3)};let v=unsafe{std::slice::from_raw_parts(impulse,3)};
    if !p.iter().chain(v).all(|f|f.is_finite()){return fail(NM_E_ARG,"nonfinite animal hit")}
    a.horse.let_go();
    a.horse.hit(part as usize,Vec3::from_slice(p)/a.units.len(),
        Vec3::from_slice(v)/(a.units.mass()*a.units.len()/a.units.time()),damage);0
}
/// Upstream controller parameter names; rejects unsupported settings.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_set(a:*mut NmAnimal,name:*const c_char,value:*const c_char)->i32{
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    let (Some(name),Some(value))=(unsafe{text(name)},unsafe{text(value)})else{return fail(NM_E_ARG,"invalid setting strings")};
    if a.horse.set(name,value){0}else{fail(NM_E_ARG,"unsupported animal setting")}
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_state(a:*const NmAnimal,buf:*mut c_char,len:i32)->i32{
    let Some(a)=(unsafe{a.as_ref()})else{return fail(NM_E_ARG,"null animal")};unsafe{put(&a.horse.state(),buf,len)}
}
