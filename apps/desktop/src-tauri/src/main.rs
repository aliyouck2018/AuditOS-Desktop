#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[tauri::command]
async fn probe_sidecar() -> Result<String,String>{
    // M0 developer preview only. No writable paths or arguments from webview.
    let python=std::env::var_os("AUDITOS_PYTHON").ok_or("Set AUDITOS_PYTHON to the development Python executable")?;
    let repo=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let python=std::path::PathBuf::from(python);
    tauri::async_runtime::spawn_blocking(move ||auditos_poc_core::probe(&python,&repo)).await.map_err(|e|e.to_string())?
}
fn main(){
    tauri::Builder::default().invoke_handler(tauri::generate_handler![probe_sidecar])
        .run(tauri::generate_context!()).expect("error while running AuditOS technical preview");
}
