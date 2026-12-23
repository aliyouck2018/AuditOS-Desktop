//! M0 development-only bridge: allowed fixed probe, no client data, no keys.
use std::{io::Read,path::Path,process::{Command,Stdio},thread,time::{Duration,Instant}};
pub fn probe(python: &Path, repo: &Path) -> Result<String,String> {
    // Operator-configured executable/root; UI cannot supply an arbitrary path.
    let mut child=Command::new(python).args(["-m","poc.sidecar","probe"])
        .current_dir(repo).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|e|format!("Sidecar unavailable: {e}"))?;
    let start=Instant::now();
    loop {
        if let Some(status)=child.try_wait().map_err(|e|e.to_string())? {
            if !status.success(){return Err(format!("Sidecar exited {status}"));}
            let mut bytes=Vec::new();
            child.stdout.take().ok_or("Missing stdout")?.take(4097).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
            if bytes.len()>4096{return Err("Output exceeds fixed probe limit".into())}
            return String::from_utf8(bytes).map_err(|e|e.to_string())
        }
        if start.elapsed()>Duration::from_secs(10){let _=child.kill();let _=child.wait();return Err("Sidecar probe timed out".into())}
        thread::sleep(Duration::from_millis(20));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_exe_is_error() {
        assert!(probe(Path::new("/definitely-missing-auditos-python"),Path::new(".")).is_err());
    }
}
