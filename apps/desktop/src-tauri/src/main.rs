#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use auditos_foundation::{CabinetInput,Edition,Pack,Profile,Store};
use std::{path::PathBuf,sync::Mutex};
use tauri::Manager;
struct NativeProfile(Mutex<Result<Store,String>>);
#[cfg(windows)]
fn key(path:&std::path::Path)->Result<[u8;32],String>{
 use rand::{rngs::OsRng,RngCore};
 let entry=keyring::Entry::new("AuditOS-Desktop","foundation-profile-v1").map_err(|_|"CREDENTIAL_STORE_UNAVAILABLE")?;
 match entry.get_password(){
  Ok(value)=>hex::decode(value).map_err(|_|"INVALID_KEY")?.try_into().map_err(|_|"INVALID_KEY".into()),
  Err(keyring::Error::NoEntry)=>{
   if path.exists(){return Err("MISSING_PROFILE_KEY".into())}
   let mut raw=[0u8;32];OsRng.fill_bytes(&mut raw);entry.set_password(&hex::encode(raw)).map_err(|_|"CREDENTIAL_STORE_UNAVAILABLE")?;Ok(raw)
  },
  Err(_)=>Err("CREDENTIAL_STORE_UNAVAILABLE".into())
 }
}
#[cfg(not(windows))]
fn key(_: &std::path::Path)->Result<[u8;32],String>{Err("NATIVE_PROFILE_REQUIRES_WINDOWS".into())}
fn store(path:PathBuf)->Result<Store,String>{
 let k=key(&path)?;Ok(Store::new(path,k,Edition::Standard))
}
#[tauri::command]
fn read_profile(state:tauri::State<'_,NativeProfile>)->Result<Option<Profile>,String>{
 let locked=state.0.lock().map_err(|_|"PROFILE_LOCK_FAILED")?;
 locked.as_ref().map_err(|e|e.clone())?.load()
}
#[tauri::command]
fn initialize_profile(state:tauri::State<'_,NativeProfile>,cabinet:CabinetInput)->Result<Profile,String>{
 let locked=state.0.lock().map_err(|_|"PROFILE_LOCK_FAILED")?;
 locked.as_ref().map_err(|e|e.clone())?.initialize(cabinet)
}
#[tauri::command]
fn check_pack(state:tauri::State<'_,NativeProfile>,pack:Pack)->Result<(),String>{
 let locked=state.0.lock().map_err(|_|"PROFILE_LOCK_FAILED")?;
 locked.as_ref().map_err(|e|e.clone())?.check_pack(pack)
}
fn main(){
 tauri::Builder::default().setup(|app|{
  let result=app.path().app_local_data_dir().map(|p|p.join("foundation-profile-v1.enc")).map_err(|_|"PROFILE_PATH_UNAVAILABLE".to_string()).and_then(store);
  app.manage(NativeProfile(Mutex::new(result)));Ok(())
 }).invoke_handler(tauri::generate_handler![read_profile,initialize_profile,check_pack])
 .run(tauri::generate_context!()).expect("error while running AuditOS foundation");
}
