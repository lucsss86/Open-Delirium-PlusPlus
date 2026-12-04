//! Godot compatibility API for the actual upstream 0.9.3 SDK.
use crate::*;
#[unsafe(no_mangle)] pub extern "C" fn nm_core_version()->i32{903}
#[unsafe(no_mangle)] pub extern "C" fn nm_number_schema()->i32{1107}
#[unsafe(no_mangle)] pub extern "C" fn nm_numbers_are_provisional()->i32{delirium_data::kv::own() as i32}
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_unlock_own(profile:*const c_char)->i32{
    match delirium_data::kv::unlock_own(unsafe{text(profile)}){
        Ok(missing)=>missing.len() as i32,Err(e)=>fail(NM_E_PARSE,format!("nm_unlock_own: {e}"))}
}
/// Public no-game fork's authored fixture. The host may instead load its own
/// private Fred profile using the original nm_init_character entrypoint.
#[unsafe(no_mangle)] pub unsafe extern "C" fn nm_own_character(buf:*mut c_char,len:i32)->i32{
    unsafe{put(include_str!("homer-own.json"),buf,len)}
}
