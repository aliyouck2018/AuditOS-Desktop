//! Test-only, local JSON-lines driver for Chromium integration. Never shipped.
use auditos_business::{LocalService, Request};
use auditos_foundation::{CabinetInput, Edition, Pack, ProfileLease, Store};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, BufRead, Write},
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--fixture-dir")) {
        return Err("fixture-only driver: --fixture-dir required".into());
    }
    let dir = PathBuf::from(args.next().ok_or("missing fixture dir")?);
    if args.next().is_some() {
        return Err("unexpected arguments".into());
    }
    let marker = dir.join(".auditos-test-fixture");
    if marker.exists() {
        if fs::read(&marker)? != b"AuditOS fixture only v1" {
            return Err("invalid fixture marker".into());
        }
    } else {
        if fs::read_dir(&dir)?.next().is_some() {
            return Err("refusing nonempty directory".into());
        }
        fs::write(&marker, b"AuditOS fixture only v1")?
    }
    let profile_path = dir.join("foundation-profile-v1.enc");
    let lease = ProfileLease::acquire(&profile_path).map_err(|_| "fixture locked")?;
    let key = [0x5a; 32]; // synthetic key for isolated test data only
    let mut s = LocalService::new(
        lease,
        Store::new(profile_path, key, Edition::Standard),
        &key,
    )?;
    for line in io::stdin().lock().lines() {
        let response = (|| -> Result<Value, String> {
            let v: Value =
                serde_json::from_str(&line.map_err(|_| "IO")?).map_err(|_| "INVALID_JSON")?;
            let cmd = v["command"].as_str().ok_or("INVALID_COMMAND")?;
            match cmd {
                "read_profile" => {
                    serde_json::to_value(s.read_profile()?).map_err(|_| "SERDE".into())
                }
                "initialize_profile" => serde_json::to_value(
                    s.initialize_profile(
                        serde_json::from_value::<CabinetInput>(v["args"]["cabinet"].clone())
                            .map_err(|_| "INVALID_INPUT")?,
                    )?,
                )
                .map_err(|_| "SERDE".into()),
                "check_pack" => {
                    s.check_pack(
                        serde_json::from_value::<Pack>(v["args"]["pack"].clone())
                            .map_err(|_| "INVALID_INPUT")?,
                    )?;
                    Ok(Value::Null)
                }
                "business_dispatch" => s.execute(
                    serde_json::from_value::<Request>(v["args"]["request"].clone())
                        .map_err(|_| "INVALID_REQUEST")?,
                ),
                _ => Err("INVALID_COMMAND".into()),
            }
        })();
        let line = match response {
            Ok(v) => json!({"ok":true,"value":v}),
            Err(e) => json!({"ok":false,"error":e}),
        };
        println!("{}", line);
        io::stdout().flush()?;
    }
    Ok(())
}
