#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod native_export;
use auditos_business::sidecar;
use auditos_business::{with_job, JobControl, LocalService, Request};
use auditos_foundation::{CabinetInput, Edition, LeaseError, Pack, Profile, ProfileLease, Store};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::Manager;
use zeroize::Zeroizing;
struct NativeProfile(Arc<Mutex<Result<LocalService, String>>>);
#[derive(Default)]
struct NativeJobs(Arc<Mutex<Option<(String, Arc<JobControl>)>>>);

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
        .map(LocalService::with_document_engine)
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
async fn business_dispatch(
    state: tauri::State<'_, NativeProfile>,
    jobs: tauri::State<'_, NativeJobs>,
    request: Request,
    job_id: Option<String>,
) -> Result<serde_json::Value, String> {
    let state = state.0.clone();
    let registry = jobs.0.clone();
    let job = if let Some(id) = job_id.as_ref() {
        if id.len() > 64 || id.is_empty() {
            return Err("JOB_INVALID".into());
        }
        let mut guard = registry.lock().map_err(|_| "JOB_LOCK")?;
        if guard.is_some() {
            return Err("JOB_BUSY".into());
        }
        let control = Arc::new(JobControl::new());
        *guard = Some((id.clone(), control.clone()));
        Some(control)
    } else {
        None
    };
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut locked = state.lock().map_err(|_| "PROFILE_LOCK_FAILED")?;
        let service = locked.as_mut().map_err(|e| e.clone())?;
        if let Some(control) = job {
            with_job(control, || service.execute(request))
        } else {
            service.execute(request)
        }
    })
    .await;
    if job_id.is_some() {
        *registry.lock().map_err(|_| "JOB_LOCK")? = None;
    }
    result.map_err(|_| "JOB_FAILED".to_string()).and_then(|v| v)
}
#[tauri::command]
fn business_job_status(
    jobs: tauri::State<'_, NativeJobs>,
    job_id: String,
) -> Result<serde_json::Value, String> {
    let guard = jobs.0.lock().map_err(|_| "JOB_LOCK")?;
    let job = guard
        .as_ref()
        .filter(|(id, _)| id == &job_id)
        .ok_or("JOB_NOT_FOUND")?;
    Ok(job.1.status())
}
#[tauri::command]
fn business_job_cancel(jobs: tauri::State<'_, NativeJobs>, job_id: String) -> Result<bool, String> {
    let guard = jobs.0.lock().map_err(|_| "JOB_LOCK")?;
    let job = guard
        .as_ref()
        .filter(|(id, _)| id == &job_id)
        .ok_or("JOB_NOT_FOUND")?;
    Ok(job.1.cancel())
}
#[tauri::command]
async fn engine_status() -> Result<sidecar::EngineStatus, String> {
    tauri::async_runtime::spawn_blocking(sidecar::ping)
        .await
        .map_err(|_| "ENGINE_JOB_FAILED".to_string())?
}
#[tauri::command]
async fn export_letter(
    state: tauri::State<'_, NativeProfile>, window: tauri::WebviewWindow,
    mission_id: String, letter_id: String, format: String,
) -> Result<bool, String> {
    #[cfg(windows)]
    let owner = window.hwnd().map_err(|_| "LETTER_EXPORT_FAILED")?.0 as usize;
    #[cfg(not(windows))]
    let owner = { let _ = window; 0usize };
    let profile = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (name, bytes) = {
            let mut locked = profile.lock().map_err(|_| "PROFILE_LOCK_FAILED")?;
            locked.as_mut().map_err(|e| e.clone())?.export_letter_bytes(&mission_id, &letter_id, &format)?
        };
        native_export::save(name, bytes, &format, owner)
    }).await.map_err(|_| "LETTER_EXPORT_FAILED".to_string())?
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
            app.manage(NativeProfile(Arc::new(Mutex::new(result))));
            app.manage(NativeJobs::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_profile,
            initialize_profile,
            check_pack,
            business_dispatch,
            business_job_status,
            business_job_cancel,
            engine_status,
            export_letter
        ])
        .run(tauri::generate_context!())
        .expect("error while running AuditOS");
}
