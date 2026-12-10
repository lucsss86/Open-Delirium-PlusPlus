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
    if !a.is_null(){
        let key=a as usize;
        for &world in WORLDS.lock().unwrap_or_else(|e|e.into_inner()).iter(){
            unsafe { &*(world as *const NmWorld) }.3.lock().unwrap_or_else(|e|e.into_inner()).1.retain(|e|e.0!=key);
        }
        drop(unsafe{Box::from_raw(a)})
    }
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_step(a:*mut NmAnimal,w:*const NmWorld,dt:f32)->i32{
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    let Some(w)=(unsafe{w.as_ref()})else{return fail(NM_E_ARG,"null world")};
    if !dt.is_finite()||!(0.0..=0.25).contains(&dt){return fail(NM_E_ARG,"animal dt outside 0..0.25")}
    if a.units.len()!=w.2.len()||a.units.time()!=w.2.time()||a.units.mass()!=w.2.mass(){return fail(NM_E_ARG,"animal and world scales differ")}
    let me=a as *mut NmAnimal as usize;
    let capsules:Vec<_>=w.3.lock().unwrap_or_else(|e|e.into_inner()).1.iter().filter(|e|e.0!=me).flat_map(|e|e.2.iter().copied()).collect();
    let mut hits=vec![];
    a.horse.doll.ob_hits.clear();
    a.bank+=dt/a.units.time();
    while a.bank>=1.0/60.0-1e-6{
        a.horse.step(&w.0,1.0/60.0,&w.1,&capsules);
        hits.append(&mut a.horse.doll.ob_hits);
        a.bank-=1.0/60.0;
    }
    a.horse.doll.ob_hits=hits;
    let own:Vec<delirium::ragdoll::Capsule>=a.horse.doll.capsules().zip(&a.horse.build.parts).enumerate().map(|(k,(t,p))|{
        let axis=t.rotation*Vec3::Y*p.half;
        (t.translation-axis,t.translation+axis,p.radius,a.horse.doll.motion(k).0,true)
    }).collect();
    let mut bodies=w.3.lock().unwrap_or_else(|e|e.into_inner());
    bodies.0+=1;let now=bodies.0;
    match bodies.1.iter_mut().find(|e|e.0==me){
        Some(e)=>{e.1=now;e.2=own;},None=>bodies.1.push((me,now,own,false))
    }
    0
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_box_impulses(a:*const NmAnimal,w:*const NmWorld,out:*mut f32,count:i32)->i32 {
    let Some(a)=(unsafe{a.as_ref()})else{return fail(NM_E_ARG,"null animal")};
    let Some(w)=(unsafe{w.as_ref()})else{return fail(NM_E_ARG,"null world")};
    if count<0 || count as usize!=boxes(w) || (count>0 && out.is_null()){return fail(NM_E_ARG,"bad impulse buffer")}
    if count==0{return 0}
    let out=unsafe{std::slice::from_raw_parts_mut(out,count as usize*6)};out.fill(0.0);
    box_impulses(w,a.horse.doll.ob_hits.iter().copied(),out);
    count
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


#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_move(a:*mut NmAnimal,x:f32,y:f32)->i32{
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    if !x.is_finite()||!y.is_finite(){return fail(NM_E_ARG,"invalid animal movement")}
    let mut v=Vec3::new(x,y,0.0);let n=v.length();if !n.is_finite(){return fail(NM_E_ARG,"animal movement overflow")};if n>1.0{v/=n;}
    a.horse.walk=if a.horse.dead{Vec3::ZERO}else{v};0
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_part_info(a:*const NmAnimal,k:i32,out:*mut f32,len:i32)->i32{
    let Some(a)=(unsafe{a.as_ref()})else{return fail(NM_E_ARG,"null animal")};
    if k<0||out.is_null()||len<4{return fail(NM_E_ARG,"animal part info requires 4 floats")}
    let Some(p)=a.horse.build.parts.get(k as usize)else{return fail(NM_E_ARG,"invalid animal part")};
    let row=[a.horse.doll.part_mass(k as usize)*a.units.mass(),p.radius*a.units.len(),p.half*a.units.len(),p.parent.map_or(-1.0,|k|k as f32)];
    unsafe{std::ptr::copy_nonoverlapping(row.as_ptr(),out,4)};4
}
/// Expose existing reconstructed animal task handlers, not original game code.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_task_json(a:*mut NmAnimal,json:*const c_char,out:*mut c_char,len:i32)->i32{
    use delirium::animals::gametask::{joaat,SentMessage,SentParam,Val};
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    let Some(json)=(unsafe{text(json)})else{return fail(NM_E_ARG,"null animal task")};
    if json.len()>16384{return fail(NM_E_ARG,"animal task too large")}
    let Ok(value)=serde_json::from_str::<serde_json::Value>(json)else{return fail(NM_E_PARSE,"invalid animal task JSON")};
    let Some(name)=value.get("message").and_then(|v|v.as_str())else{return fail(NM_E_ARG,"missing animal message")};
    let hash=match name.to_ascii_lowercase().as_str(){"quadrupedbase"=>joaat(name),"quadlimblimit"=>0xe35a5d1a,"setopposegravity"|"stayupright"=>joaat(name),_=>return fail(NM_E_MESSAGE,"animal message not implemented")};
    let Some(params)=value.get("params").and_then(|v|v.as_object())else{return fail(NM_E_ARG,"missing animal params")};
    if params.len()>96{return fail(NM_E_ARG,"too many animal params")}
    let mut list=Vec::with_capacity(params.len());
    for (label,value) in params {
        let val=if let Some(v)=value.as_bool(){Val::Bool(v)}else if let Some(n)=value.as_i64().and_then(|n|i32::try_from(n).ok()){Val::Int(n)}else if let Some(n)=value.as_f64(){let f=n as f32;if !f.is_finite(){return fail(NM_E_ARG,"nonfinite animal parameter")};Val::Float(f)}else if let Some(v)=value.as_str(){Val::Name(v.to_owned())}else if let Some(v)=value.as_array(){if v.len()!=3{return fail(NM_E_ARG,"animal vector must have 3 elements")};let mut p=[0.0;3];for k in 0..3{let Some(n)=v[k].as_f64()else{return fail(NM_E_ARG,"invalid animal vector")};p[k]=n as f32;if !p[k].is_finite(){return fail(NM_E_ARG,"nonfinite animal vector")};}Val::Vec3(p)}else{return fail(NM_E_ARG,"unsupported animal parameter")};
        let param_hash=if hash==0xe35a5d1a{match label.to_ascii_lowercase().as_str(){"limb"=>0x4e70182d,"kind"=>0x3165b05d,"dir"=>0x34df9828,"min"=>0xfe30e6f3,"max"=>0x606068c4,"a38"=>0x7fb46a89,"a3c"=>0xd2e95bdb,_=>joaat(label)}}else{label.strip_prefix("0x").and_then(|s|u32::from_str_radix(s,16).ok()).unwrap_or_else(||joaat(label))};
        list.push(SentParam{hash:param_hash,label:label.clone(),val});
    }
    if hash==0xe35a5d1a {
        let Some(limb)=params.get("limb").and_then(|v|v.as_u64())else{return fail(NM_E_ARG,"limb limit requires integer limb")};
        if limb>3{return fail(NM_E_ARG,"animal limb index must be 0..3")}
        let lo=params.get("min").and_then(|v|v.as_f64()).unwrap_or(-std::f64::consts::PI);
        let hi=params.get("max").and_then(|v|v.as_f64()).unwrap_or(std::f64::consts::PI);
        if lo>hi||lo< -std::f64::consts::TAU||hi>std::f64::consts::TAU{return fail(NM_E_ARG,"invalid animal limb range")}
    }
    let items=list.len();let messages=[SentMessage{hash,label:name.to_owned(),params:list,task_side:false,force:false,reset:false,other:vec![],items}];
    let status=a.horse.task(&messages).join("\n");unsafe{put(&status,out,len)}
}


const UPSTREAM_HORSE_FRAGMENT: &str = include_str!("../../../delirium-room/src/horse_body/horse_frag.txt");
const UPSTREAM_TASK_XML: &str = include_str!("../../../delirium-room/src/horse_body/physicstasks.xml");

fn upstream_task_sets() -> Option<&'static [delirium::animals::gametask::Set]> {
    static SETS: std::sync::OnceLock<Option<Vec<delirium::animals::gametask::Set>>> = std::sync::OnceLock::new();
    SETS.get_or_init(||delirium::animals::gametask::sets(UPSTREAM_TASK_XML)).as_deref()
}
fn original_task_messages(sel:&str)->Option<Vec<delirium::animals::gametask::SentMessage>> {
    use delirium::animals::gametask::{selects,merge};
    let want=if sel.contains('/') {sel.to_owned()}else{format!("CTaskNMQuadruped/{sel}")};
    let selected=upstream_task_sets()?.iter().filter(|s|selects(&want,&s.path)).take(1).collect::<Vec<_>>();
    if selected.is_empty(){None}else{Some(merge(selected))}
}
/// The exact bundled upstream task profile; uses the original room selection
/// and merge behavior, with no RDR2 executable or archive required.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_apply_upstream_task(a:*mut NmAnimal,selector:*const c_char,out:*mut c_char,len:i32)->i32 {
    let Some(a)=(unsafe{a.as_mut()})else{return fail(NM_E_ARG,"null animal")};
    let Some(selector)=(unsafe{text(selector)})else{return fail(NM_E_ARG,"invalid selector")};
    if selector.len()>256{return fail(NM_E_ARG,"selector too long")}
    let Some(messages)=original_task_messages(selector)else{return fail(NM_E_MESSAGE,"upstream animal task set not found")};
    let status=a.horse.task(&messages).join("\n");
    unsafe{put(&status,out,len)}
}
/// Original no-game horse body (index -1), or original farm fixtures (0..6).
/// Initializes the existing RDR2 controller with its bundled stand profile.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_animal_create_upstream(w:*const NmWorld,index:i32,position:*const f32,facing:f32)->*mut NmAnimal {
    let Some(w)=(unsafe{w.as_ref()})else{fail(NM_E_ARG,"null world");return std::ptr::null_mut()};
    let Some(fragment)=(if index==-1{Some(UPSTREAM_HORSE_FRAGMENT)}else{rdr2frag::ANIMALS.get(index as usize).map(|a|a.1)})else{fail(NM_E_ARG,"invalid animal index");return std::ptr::null_mut()};
    if position.is_null()||!facing.is_finite(){fail(NM_E_ARG,"invalid animal pose");return std::ptr::null_mut()}
    let p=unsafe{std::slice::from_raw_parts(position,3)};
    if !p.iter().all(|v|v.is_finite()){fail(NM_E_ARG,"invalid position");return std::ptr::null_mut()}
    let Some(messages)=original_task_messages("stand")else{fail(NM_E_STATE,"missing original stand task");return std::ptr::null_mut()};
    match rdr2frag::Frag::from_text(fragment).and_then(|f|Horse::new(rdr2frag::BUILT_IN_XML,f,Vec3::from_slice(p)/w.2.len(),facing)) {
        Ok(mut horse)=>{
            horse.animal=index.max(0) as usize;
            horse.body=if index==-1{1}else{index as u8+2};
            if index==0{horse.leg_cap=2.0;}if index==4{horse.leg_cap=3.0;}
            horse.rdr2=true;horse.hold=false;
            horse.task(&messages);
            Box::into_raw(Box::new(NmAnimal{horse,units:w.2,bank:0.0}))
        }
        Err(e)=>{fail(NM_E_STATE,e);std::ptr::null_mut()}
    }
}
#[cfg(test)]
mod original_tests {
    use super::*;
    #[test] fn bundled_original_stand(){
        let m=original_task_messages("stand").expect("original stand set");
        assert!(m.iter().any(|m|m.hash==delirium::animals::gametask::joaat("quadrupedbase")));
    }
    #[test] fn bundled_original_horse_constructs(){
        // Standalone tests must initialize the same number profile as SDK hosts.
        delirium_data::kv::unlock_own(None).expect("initialize no-game physics constants");
        let f=rdr2frag::Frag::from_text(UPSTREAM_HORSE_FRAGMENT).unwrap();
        let h=Horse::new(rdr2frag::BUILT_IN_XML,f,Vec3::ZERO,0.0).unwrap();
        assert!(h.build.parts.len()>20);
    }
}

/// Uses the original room alias/parameter mapper to preview or explicitly
/// dispatch an upstream humanoid task profile. Unsupported items are reported;
/// this does not claim that every RDR2 message has a native implementation.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_upstream_humanoid_task(a:*mut NmAgent,w:*const NmWorld,selector:*const c_char,apply:i32,out:*mut c_char,len:i32)->i32{
    use delirium::animals::gametask::{selects,merge,port_message,line};
    let Some(selector)=(unsafe{text(selector)})else{return fail(NM_E_ARG,"invalid task selector")};
    if selector.len()>256||!selector.contains('/')||!(0..=1).contains(&apply){return fail(NM_E_ARG,"provide task/set selector and apply 0 or 1")}
    if apply==1&&(a.is_null()||w.is_null()||out.is_null()||len<=0){return fail(NM_E_ARG,"apply requires agent, world and report buffer")}
    let Some(all)=upstream_task_sets()else{return fail(NM_E_STATE,"original task XML failed to parse")};
    let selected:Vec<_>=all.iter().filter(|s|selects(selector,&s.path)).collect();
    if selected.is_empty(){return fail(NM_E_MESSAGE,"original task set not found")}
    let mut rows=Vec::new();
    for m in merge(selected){
        if let Some(port)=port_message(m.hash){
            let (command,unmapped)=line(&m,port);
            let result=if apply==1{
                match std::ffi::CString::new(command.as_str()){
                    Ok(c)=>Some(unsafe{nm_msg_send_text(a,w,c.as_ptr())}),
                    Err(_)=>Some(NM_E_ARG),
                }
            }else{None};
            rows.push(serde_json::json!({"upstream":m.label,"native":port.name,"command":command,"unmapped":unmapped,"result":result}));
        }else{
            rows.push(serde_json::json!({"upstream":m.label,"hash":format!("{:08x}",m.hash),"native":null,"unsupported":true}));
        }
    }
    let report=serde_json::json!({"selector":selector,"apply":apply==1,"messages":rows}).to_string();
    unsafe{put(&report,out,len)}
}
