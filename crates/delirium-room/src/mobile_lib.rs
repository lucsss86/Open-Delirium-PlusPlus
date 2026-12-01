// Android native shared library. Desktop builds select --bin delirium-room.
#![cfg(target_os = "android")]
include!("main.rs");
