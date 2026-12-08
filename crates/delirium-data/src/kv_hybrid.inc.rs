// Explicit stand-in data support. This does not bypass the original-game loader.
include!("kv-legacy-slots.rs");
static OWN: AtomicBool = AtomicBool::new(false);
static OWN_MISSING: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
pub fn own() -> bool { OWN.load(Relaxed) }
fn legacy_values(text: &str) -> Result<Vec<Option<f64>>, String> {
    let mut v=vec![None;1096];
    for (line,s) in text.lines().enumerate() {
        let s=s.split('#').next().unwrap_or("").trim();if s.is_empty(){continue}
        let a:Vec<_>=s.split_whitespace().collect();
        if a.len()!=2{return Err(format!("profile line {}: slot value required",line+1))}
        let i=a[0].parse::<usize>().map_err(|_| "invalid slot")?;
        if i>=v.len(){return Err(format!("legacy slot {i} out of range"))}
        let x=if let Some(h)=a[1].strip_prefix("0x") {u64::from_str_radix(h,16).map(|i|i as f64).map_err(|_|"invalid integer")?}
              else {a[1].parse::<f64>().map_err(|_|"invalid float")?};
        if !x.is_finite() || v[i].is_some(){return Err(format!("invalid/duplicate value for slot {i}"))}
        v[i]=Some(x);
    } Ok(v)
}
// New upstream records: engineering replacements, NOT recovered GTA IV values.
fn extra_value(i:usize)->Option<f64>{match i{
    580=>Some(1800.0), // contact and joint-limit correction spring
    582=>Some(1e-12), // triangle-contact squared degeneracy tolerance
    583=>Some(0.95), // contact-normal merge threshold
    586=>Some(0.01), // near-limit correction band
    1104=>Some(65535.0),1105=>Some(1.7),1106=>Some(2.3), // room furniture brain only
    _=>None}}
pub fn unlock_own(text:Option<&str>)->Result<Vec<usize>,String>{
    let mut missing=OWN_MISSING.lock().map_err(|_|"number initialization poisoned")?;
    if OPEN.load(Relaxed){return Ok(missing.clone())}
    let values=legacy_values(text.unwrap_or(include_str!("kv-own-legacy.txt")))?;
    let mut words=Vec::with_capacity(N);
    for (i,r) in MAPS[0][44..].chunks_exact(13).enumerate(){
        if r[0]==0 {words.push((le(r,1,8),le(r,9,4) as u32));continue}
        let j=LEGACY_SLOTS[i];let value=if j>=0{values[j as usize]}else{extra_value(i)};
        let Some(v)=value else{missing.push(i);words.push((0,0));continue};
        words.push(match r[0]&127{
            2=>{let h=(v as f32).to_bits();(wide(h,r[5]),h)},
            3=>(v.to_bits(),(v as f32).to_bits()),
            _=>{let h=v as i64 as u32;(h as u64,h)}});
    }
    for (i,(w,h)) in words.into_iter().enumerate(){K64[i].store(w,Relaxed);K32[i].store(h,Relaxed)}
    OWN.store(true,Relaxed);OPEN.store(true,Relaxed);Ok(missing.clone())
}
#[cfg(test)] mod hybrid_tests {
    use super::*;
    #[test] fn shifted_records_are_identical(){
        let old=include_bytes!("kv-legacy.map");let mut count=0;
        for (i,&j) in LEGACY_SLOTS.iter().enumerate(){if j>=0{
            assert_eq!(&MAPS[0][44+i*13..57+i*13],&old[44+j as usize*13..57+j as usize*13]);count+=1}}
        assert_eq!(count,1096);
    }
    #[test] fn no_missing_physics_numbers(){
        let values=legacy_values(include_str!("kv-own-legacy.txt")).unwrap();
        for i in include_str!("kv-core-slots.txt").split_whitespace().map(|s|s.parse::<usize>().unwrap()){
            if MAPS[0][44+i*13]==0{continue}let j=LEGACY_SLOTS[i];
            assert!(if j>=0{values[j as usize].is_some()}else{extra_value(i).is_some()},"physics slot {i}")}
    }
    #[test] fn bad_profiles_do_not_publish_partial_tables(){
        for text in ["3 NaN","3 inf","1096 2","3 2\n3 4","bad","3 2 extra"]{assert!(legacy_values(text).is_err())}
    }
}
