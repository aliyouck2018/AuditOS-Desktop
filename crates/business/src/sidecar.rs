//! Sidecar transport, callable only from trusted native code.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{io::{Read, Write}, process::{Command, Stdio}, sync::Mutex, thread,
          time::{Duration, Instant}};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};

static ENGINE_LOCK: Mutex<()> = Mutex::new(());
const MAX_REQUEST: usize = 8 * 1024 * 1024;
const MAX_RESPONSE: u64 = 24 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EngineStatus {
    protocol: u8, ok: bool, engine: String, python: String, operations: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RenderResponse {
    pdf: String, docx: String, pages: Vec<String>, pdf_sha256: String, renderer: String,
}

pub(crate) struct RenderedLetter {
    pub pdf: Vec<u8>,
    pub docx: Vec<u8>,
    pub pages: Vec<String>,
    pub pdf_sha256: String,
}

// PyInstaller onefile may start a second process. A Windows Job Object terminates
// assigned descendants when the transport exits, including the timeout/error path.
#[cfg(windows)]
mod process_job {
    use std::{ffi::c_void, os::windows::io::AsRawHandle, process::Child, ptr::null_mut};
    type Handle = *mut c_void;
    #[repr(C)]
    #[derive(Default)]
    struct BasicLimit {
        process_time: i64, job_time: i64, flags: u32, min_ws: usize,
        max_ws: usize, active_limit: u32, affinity: usize, priority: u32, scheduling: u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct IoCounters { read_ops: u64, write_ops: u64, other_ops: u64, read_bytes: u64, write_bytes: u64, other_bytes: u64 }
    #[repr(C)]
    #[derive(Default)]
    struct ExtendedLimit {
        basic: BasicLimit, io: IoCounters, process_memory: usize, job_memory: usize,
        peak_process_memory: usize, peak_job_memory: usize,
    }
    #[link(name="kernel32")]
    extern "system" {
        fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, length: u32) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }
    pub(super) struct Job(Handle);
    impl Job {
        pub(super) fn new() -> super::super::Result<Self> {
            let handle = unsafe { CreateJobObjectW(null_mut(), std::ptr::null()) };
            if handle.is_null() { return Err("ENGINE_SUPERVISION_FAILED".into()); }
            let job = Self(handle);
            let mut limit = ExtendedLimit::default();
            limit.basic.flags = 0x00002000; // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            if unsafe { SetInformationJobObject(handle, 9, (&limit as *const ExtendedLimit).cast(),
                std::mem::size_of::<ExtendedLimit>() as u32) } == 0 { return Err("ENGINE_SUPERVISION_FAILED".into()); }
            Ok(job)
        }
        pub(super) fn attach(&self, child: &Child) -> super::super::Result<()> {
            if unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) } == 0 {
                return Err("ENGINE_SUPERVISION_FAILED".into());
            }
            Ok(())
        }
    }
    impl Drop for Job {
        fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
    }
}
fn run(request: Value) -> super::Result<Value> {
    let _guard = ENGINE_LOCK.try_lock().map_err(|_| "ENGINE_BUSY")?;
    let payload = serde_json::to_vec(&request).map_err(|_| "ENGINE_REQUEST_INVALID")?;
    if payload.len() > MAX_REQUEST { return Err("ENGINE_REQUEST_TOO_LARGE".into()); }
    let executable = std::env::current_exe().map_err(|_| "ENGINE_PATH_UNAVAILABLE")?;
    let path = executable.parent().ok_or("ENGINE_PATH_UNAVAILABLE")?
        .join(if cfg!(windows) { "auditos-engine.exe" } else { "auditos-engine" });
    if !path.is_file() { return Err("ENGINE_NOT_INSTALLED".into()); }
    let mut command = Command::new(&path);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    // Ignore Python-specific inherited configuration; never give the sidecar a key or DB path.
    command.env_remove("PYTHONPATH").env_remove("PYTHONHOME").env_remove("PYTHONSTARTUP");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    #[cfg(windows)]
    let job = process_job::Job::new()?;
    let mut child = command.spawn().map_err(|_| "ENGINE_START_FAILED")?;
    #[cfg(windows)]
    if let Err(e) = job.attach(&child) {
        let _ = child.kill(); let _ = child.wait(); return Err(e);
    }
    let mut input = child.stdin.take().expect("piped stdin");
    let output = child.stdout.take().expect("piped stdout");
    let writer = thread::spawn(move || input.write_all(&payload));
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        output.take(MAX_RESPONSE + 1).read_to_end(&mut bytes).map(|_| bytes)
    });
    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                if let Err(e) = super::jobs::checkpoint(0) {
                    let _ = child.kill(); let _ = child.wait(); return Err(e);
                }
                thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => { let _ = child.kill(); let _ = child.wait(); return Err("ENGINE_TIMEOUT".into()); }
            Err(_) => { let _ = child.kill(); let _ = child.wait(); return Err("ENGINE_IO_FAILED".into()); }
        }
    };
    while (!reader.is_finished() || !writer.is_finished()) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    if !reader.is_finished() || !writer.is_finished() { return Err("ENGINE_TIMEOUT".into()); }
    writer.join().map_err(|_| "ENGINE_IO_FAILED")?.map_err(|_| "ENGINE_IO_FAILED")?;
    let bytes = reader.join().map_err(|_| "ENGINE_IO_FAILED")?.map_err(|_| "ENGINE_IO_FAILED")?;
    if bytes.len() as u64 > MAX_RESPONSE { return Err("ENGINE_RESPONSE_TOO_LARGE".into()); }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| "ENGINE_RESPONSE_INVALID")?;
    if value["protocol"] != 1 { return Err("ENGINE_RESPONSE_INVALID".into()); }
    if !status.success() || value["ok"] != true {
        return Err(match value["error"].as_str() {
            Some("ENGINE_REQUEST_INVALID") => "ENGINE_REQUEST_INVALID",
            Some("ENGINE_RESPONSE_TOO_LARGE") => "ENGINE_RESPONSE_TOO_LARGE",
            _ => "ENGINE_OPERATION_FAILED",
        }.into());
    }
    Ok(value)
}

pub fn ping() -> super::Result<EngineStatus> {
    let s: EngineStatus = serde_json::from_value(run(json!({"protocol":1,"operation":"ping"}))?)
        .map_err(|_| "ENGINE_RESPONSE_INVALID")?;
    if s.engine != "auditos-engine" || s.protocol != 1 || !s.ok ||
        s.python.is_empty() || s.python.len() > 32 ||
        s.operations.iter().map(String::as_str).collect::<Vec<_>>() != vec!["ping","render_letter","aggregate"] {
        return Err("ENGINE_RESPONSE_INVALID".into());
    }
    Ok(s)
}

fn decode(value: &str, prefix: &[u8]) -> super::Result<Vec<u8>> {
    if value.len() > 8 * 1024 * 1024 { return Err("ENGINE_RESPONSE_TOO_LARGE".into()); }
    let bytes = STANDARD.decode(value).map_err(|_| "ENGINE_RESPONSE_INVALID")?;
    if !bytes.starts_with(prefix) || bytes.len() > 6 * 1024 * 1024 {
        return Err("ENGINE_RESPONSE_INVALID".into());
    }
    Ok(bytes)
}

pub(crate) fn render_letter(paragraphs: &[String], cabinet: &Value) -> super::Result<RenderedLetter> {
    let value = run(json!({"protocol":1,"operation":"render_letter","paragraphs":paragraphs,"cabinet":cabinet}))?;
    let response: RenderResponse = serde_json::from_value(value["result"].clone())
        .map_err(|_| "ENGINE_RESPONSE_INVALID")?;
    let pdf = decode(&response.pdf, b"%PDF-")?;
    let docx = decode(&response.docx, b"PK\x03\x04")?;
    if response.renderer != "reportlab-v1" || response.pdf_sha256 != hex::encode(Sha256::digest(&pdf))
        || response.pages.is_empty() || response.pages.len() > 16 {
        return Err("ENGINE_RESPONSE_INVALID".into());
    }
    for page in &response.pages { decode(page, b"\x89PNG\r\n\x1a\n")?; }
    Ok(RenderedLetter { pdf, docx, pages: response.pages, pdf_sha256: response.pdf_sha256 })
}

pub(crate) fn aggregate(rows: &[[String; 3]]) -> super::Result<Value> {
    let value = run(json!({"protocol":1,"operation":"aggregate","rows":rows}))?;
    Ok(value["result"].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_payloads() {
        assert!(decode("not base64", b"%PDF-").is_err());
        assert!(decode(&STANDARD.encode(b"PK\x03\x04"), b"%PDF-").is_err());
        assert!(decode(&STANDARD.encode(b"%PDF-1.4"), b"%PDF-").is_ok());
    }
}
