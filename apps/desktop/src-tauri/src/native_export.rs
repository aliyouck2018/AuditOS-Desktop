// Native Windows save dialog; no arbitrary renderer-provided path, no silent overwrite.
#[cfg(windows)]
pub fn save(name: String, bytes: Vec<u8>, format: &str, owner: usize) -> Result<bool, String> {
    use std::{ffi::c_void, fs::OpenOptions, io::Write, os::windows::ffi::OsStringExt, path::PathBuf, ptr::null_mut, sync::Mutex};
    static DIALOG: Mutex<()> = Mutex::new(());
    let _guard = DIALOG.try_lock().map_err(|_| "LETTER_EXPORT_BUSY")?;
    #[repr(C)]
    struct OpenFileName {
        size: u32, owner: *mut c_void, instance: *mut c_void,
        filter: *const u16, custom_filter: *mut u16, max_custom_filter: u32,
        filter_index: u32, file: *mut u16, max_file: u32,
        file_title: *mut u16, max_file_title: u32, initial_dir: *const u16,
        title: *const u16, flags: u32, file_offset: u16, file_extension: u16,
        default_ext: *const u16, custom_data: isize, hook: *mut c_void,
        template_name: *const u16, reserved: *mut c_void, reserved2: u32, flags_ex: u32,
    }
    #[link(name="comdlg32")]
    extern "system" { fn GetSaveFileNameW(dialog: *mut OpenFileName) -> i32; fn CommDlgExtendedError() -> u32; }
    let filter: Vec<u16> = match format { "pdf" => "PDF (*.pdf)\0*.pdf\0\0", "docx" => "Word (*.docx)\0*.docx\0\0", _ => return Err("LETTER_FORMAT_INVALID".into()) }.encode_utf16().collect();
    let ext: Vec<u16> = format.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "Exporter le projet non signé\0".encode_utf16().collect();
    let mut file = vec![0u16; 32768];
    let initial: Vec<u16> = name.encode_utf16().collect();
    if initial.len() >= file.len() || name.contains(['/', '\\', '\0']) { return Err("LETTER_EXPORT_FAILED".into()); }
    file[..initial.len()].copy_from_slice(&initial);
    let mut dialog = OpenFileName {
        size: std::mem::size_of::<OpenFileName>() as u32, owner: owner as *mut c_void,
        instance: null_mut(), filter: filter.as_ptr(), custom_filter: null_mut(), max_custom_filter: 0,
        filter_index: 1, file: file.as_mut_ptr(), max_file: file.len() as u32,
        file_title: null_mut(), max_file_title: 0, initial_dir: std::ptr::null(),
        title: title.as_ptr(), flags: 0x00080000 | 0x00000800 | 0x00000008 | 0x00000004,
        file_offset: 0, file_extension: 0, default_ext: ext.as_ptr(), custom_data: 0,
        hook: null_mut(), template_name: std::ptr::null(), reserved: null_mut(), reserved2: 0, flags_ex: 0,
    };
    if unsafe { GetSaveFileNameW(&mut dialog) } == 0 {
        return if unsafe { CommDlgExtendedError() } == 0 { Ok(false) } else { Err("LETTER_EXPORT_FAILED".into()) };
    }
    let end = file.iter().position(|&v| v == 0).ok_or("LETTER_EXPORT_FAILED")?;
    let path = PathBuf::from(std::ffi::OsString::from_wide(&file[..end]));
    if !path.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case(format)) { return Err("LETTER_FORMAT_INVALID".into()); }
    let mut out = OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists { "LETTER_EXPORT_EXISTS" } else { "LETTER_EXPORT_FAILED" }
    })?;
    if out.write_all(&bytes).and_then(|_| out.sync_all()).is_err() {
        drop(out); let _ = std::fs::remove_file(&path); return Err("LETTER_EXPORT_FAILED".into());
    }
    Ok(true)
}
#[cfg(not(windows))]
pub fn save(_: String, _: Vec<u8>, _: &str, _: usize) -> Result<bool, String> {
    Err("LETTER_EXPORT_UNAVAILABLE".into())
}
