#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use auditos_business::{LocalService, Request};
use auditos_foundation::{CabinetInput, Edition, LeaseError, Pack, Profile, ProfileLease, Store};
use std::{path::PathBuf, sync::Mutex};
use tauri::Manager;
use zeroize::Zeroizing;
struct NativeProfile(Mutex<Result<LocalService, String>>);

#[cfg(windows)]
fn key(path: &std::path::Path) -> Result<Zeroizing<[u8; 32]>, String> {
    use rand::{rngs::OsRng, RngCore};
    let entry = keyring::Entry::new("AuditOS-Desktop", "foundation-profile-v1")
        .map_err(|_| "CREDENTIAL_STORE_UNAVAILABLE")?;
    match entry.get_password() {
        Ok(value) => {
            let value = Zeroizing::new(value);
            let mut raw = Zeroizing::new([0u8; 32]);
            hex::decode_to_slice(value.as_bytes(), &mut *raw).map_err(|_| "INVALID_KEY")?;
            Ok(raw)
        }
        Err(keyring::Error::NoEntry) => {
            let parent = path.parent().ok_or("PROFILE_PATH_UNAVAILABLE")?;
            // Never generate a replacement if any existing store or journal needs the original key.
            for candidate in [
                path.to_path_buf(),
                parent.join("business-v1.db"),
                parent.join("business-v1.db-journal"),
                parent.join("business-v1.db-wal"),
                parent.join("business-v1.db-shm"),
            ] {
                if candidate
                    .try_exists()
                    .map_err(|_| "PROFILE_PATH_UNAVAILABLE")?
                {
                    return Err("MISSING_PROFILE_KEY".into());
                }
            }
            let mut raw = Zeroizing::new([0u8; 32]);
            OsRng.fill_bytes(&mut *raw);
            let encoded = Zeroizing::new(hex::encode(&*raw));
            entry
                .set_password(encoded.as_str())
                .map_err(|_| "CREDENTIAL_STORE_UNAVAILABLE")?;
            Ok(raw)
        }
        Err(_) => Err("CREDENTIAL_STORE_UNAVAILABLE".into()),
    }
}
#[cfg(not(windows))]
fn key(_: &std::path::Path) -> Result<Zeroizing<[u8; 32]>, String> {
    Err("NATIVE_PROFILE_REQUIRES_WINDOWS".into())
}

fn store(path: PathBuf) -> Result<LocalService, String> {
    let lease = match ProfileLease::acquire(&path) {
        Ok(lease) => lease,
        Err(LeaseError::Busy) => std::process::exit(0),
        Err(LeaseError::Unavailable) => return Err("PROFILE_LOCK_UNAVAILABLE".into()),
    };
    let k = key(&path)?;
    LocalService::new(lease, Store::new(path, *k, Edition::Standard), &k)
}
#[tauri::command]
fn read_profile(state: tauri::State<'_, NativeProfile>) -> Result<Option<Profile>, String> {
    let locked = state.0.lock().map_err(|_| "PROFILE_LOCK_FAILED")?;
    locked.as_ref().map_err(|e| e.clone())?.read_profile()
}
#[tauri::command]
fn initialize_profile(
    state: tauri::State<'_, NativeProfile>,
    cabinet: CabinetInput,
) -> Result<Profile, String> {
    let locked = state.0.lock().map_err(|_| "PROFILE_LOCK_FAILED")?;
    locked
        .as_ref()
        .map_err(|e| e.clone())?
        .initialize_profile(cabinet)
}
#[tauri::command]
fn check_pack(state: tauri::State<'_, NativeProfile>, pack: Pack) -> Result<(), String> {
    let locked = state.0.lock().map_err(|_| "PROFILE_LOCK_FAILED")?;
    locked.as_ref().map_err(|e| e.clone())?.check_pack(pack)
}
#[tauri::command]
fn business_dispatch(
    state: tauri::State<'_, NativeProfile>,
    request: Request,
) -> Result<serde_json::Value, String> {
    let mut locked = state.0.lock().map_err(|_| "PROFILE_LOCK_FAILED")?;
    locked.as_mut().map_err(|e| e.clone())?.execute(request)
}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let result = app
                .path()
                .app_local_data_dir()
                .map(|p| p.join("foundation-profile-v1.enc"))
                .map_err(|_| "PROFILE_PATH_UNAVAILABLE".to_string())
                .and_then(store);
            app.manage(NativeProfile(Mutex::new(result)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_profile,
            initialize_profile,
            check_pack,
            business_dispatch
        ])
        .run(tauri::generate_context!())
        .expect("error while running AuditOS");
}
