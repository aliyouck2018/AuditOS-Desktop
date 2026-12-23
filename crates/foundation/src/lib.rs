//! M1: native authority for first-launch configuration and capability decisions.
//! Stores only cabinet settings, not audit missions or customer records.
mod profile_lease;
use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
pub use profile_lease::{LeaseError, ProfileLease};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
const AAD: &[u8] = b"AuditOS foundation profile v1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    Standard,
    Enterprise,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pack {
    Syscohada,
    Banking,
    Insurance,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Local,
    Cloud,
    PrivateServer,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CabinetInput {
    pub name: String,
    pub country: String,
    pub currency: String,
    pub address: String,
    pub registration: String,
    pub actor: String,
    pub mode: Mode,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub schema_version: u32,
    pub cabinet: CabinetInput,
    pub edition: Edition,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_binding: Option<BusinessBinding>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BusinessBinding {
    pub id: String,
    pub state: BusinessState,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BusinessState {
    Pending,
    Ready,
}
fn valid_binding(b: &BusinessBinding) -> bool {
    b.id.len() == 36
        && b.id.bytes().enumerate().all(|(i, c)| {
            if [8, 13, 18, 23].contains(&i) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}
pub fn packs(edition: &Edition) -> Vec<Pack> {
    match edition {
        Edition::Standard => vec![Pack::Syscohada],
        Edition::Enterprise => vec![Pack::Syscohada, Pack::Banking, Pack::Insurance],
    }
}
pub fn ensure_pack(edition: &Edition, pack: &Pack) -> Result<(), String> {
    if packs(edition).contains(pack) {
        Ok(())
    } else {
        Err("PACK_NOT_ENTITLED".into())
    }
}
impl CabinetInput {
    pub fn normalize(mut self) -> Result<Self, String> {
        self.name = self.name.trim().into();
        self.country = self.country.trim().into();
        self.currency = self.currency.trim().into();
        self.address = self.address.trim().into();
        self.registration = self.registration.trim().into();
        self.actor = self.actor.trim().into();
        if self.name.is_empty()
            || self.actor.is_empty()
            || self.name.chars().count() > 140
            || self.actor.chars().count() > 120
            || self.registration.chars().count() > 100
            || self.address.chars().count() > 250
        {
            return Err("INVALID_CABINET_FIELDS".into());
        }
        if ![
            "CM", "CG", "GA", "TD", "CF", "GQ", "CI", "SN", "BJ", "TG", "BF", "ML", "NE", "GN",
            "GW", "CD", "KM",
        ]
        .contains(&self.country.as_str())
        {
            return Err("COUNTRY_UNSUPPORTED".into());
        }
        if !["XAF", "XOF", "CDF", "GNF", "KMF"].contains(&self.currency.as_str()) {
            return Err("CURRENCY_UNSUPPORTED".into());
        }
        if self.mode != Mode::Local {
            return Err("CLOUD_NOT_IMPLEMENTED".into());
        }
        let expected = match self.country.as_str() {
            "CM" | "CG" | "GA" | "TD" | "CF" | "GQ" => "XAF",
            "CD" => "CDF",
            "GN" => "GNF",
            "KM" => "KMF",
            _ => "XOF",
        };
        if self.currency != expected {
            return Err("CURRENCY_COUNTRY_MISMATCH".into());
        }
        Ok(self)
    }
}
pub struct Store {
    file: PathBuf,
    key: [u8; 32],
    edition: Edition,
}
impl Store {
    pub fn new(file: PathBuf, key: [u8; 32], edition: Edition) -> Self {
        Self { file, key, edition }
    }
    pub fn path(&self) -> &Path {
        &self.file
    }
    fn cipher(&self) -> Aes256Gcm {
        Aes256Gcm::new_from_slice(&self.key).expect("32 byte key")
    }
    pub fn load(&self) -> Result<Option<Profile>, String> {
        let bytes = match fs::read(&self.file) {
            Ok(x) => x,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("PROFILE_READ_FAILED".into()),
        };
        if bytes.len() < 29 || bytes.len() > 65536 || bytes[0] != 1 {
            return Err("PROFILE_INVALID".into());
        }
        let clear = self
            .cipher()
            .decrypt(
                Nonce::from_slice(&bytes[1..13]),
                Payload {
                    msg: &bytes[13..],
                    aad: AAD,
                },
            )
            .map_err(|_| "PROFILE_AUTHENTICATION_FAILED")?;
        let profile: Profile = serde_json::from_slice(&clear).map_err(|_| "PROFILE_INVALID")?;
        if !matches!(
            (profile.schema_version, &profile.business_binding),
            (1, None) | (2, Some(_))
        ) || profile
            .business_binding
            .as_ref()
            .is_some_and(|b| !valid_binding(b))
            || profile.edition != self.edition
            || profile.role != "local_admin"
        {
            return Err("PROFILE_POLICY_MISMATCH".into());
        }
        profile.cabinet.clone().normalize()?;
        Ok(Some(profile))
    }
    pub fn initialize(&self, cabinet: CabinetInput) -> Result<Profile, String> {
        if self.load()?.is_some() {
            return Err("PROFILE_EXISTS".into());
        }
        let profile = Profile {
            schema_version: 1,
            cabinet: cabinet.normalize()?,
            edition: self.edition.clone(),
            role: "local_admin".into(),
            business_binding: None,
        };
        self.write_profile(&profile, false)?;
        Ok(profile)
    }
    // Called only by the native service while holding the profile lease.
    // A committed identity is immutable; pending cannot be reset or downgraded.
    pub fn bind_business(&self, binding: BusinessBinding) -> Result<Profile, String> {
        if !valid_binding(&binding) {
            return Err("PROFILE_INVALID".into());
        }
        let mut profile = self.load()?.ok_or("PROFILE_REQUIRED")?;
        match &profile.business_binding {
            None => {}
            Some(old) if old == &binding => return Ok(profile),
            Some(old)
                if old.id == binding.id
                    && old.state == BusinessState::Pending
                    && binding.state == BusinessState::Ready => {}
            _ => return Err("BUSINESS_BINDING_MISMATCH".into()),
        }
        profile.schema_version = 2;
        profile.business_binding = Some(binding);
        self.write_profile(&profile, true)?;
        Ok(profile)
    }
    fn write_profile(&self, profile: &Profile, replace: bool) -> Result<(), String> {
        let clear = serde_json::to_vec(&profile).map_err(|_| "PROFILE_INVALID")?;
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        let encrypted = self
            .cipher()
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: &clear,
                    aad: AAD,
                },
            )
            .map_err(|_| "PROFILE_ENCRYPTION_FAILED")?;
        let parent = self.file.parent().ok_or("PROFILE_PATH_INVALID")?;
        fs::create_dir_all(parent).map_err(|_| "PROFILE_WRITE_FAILED")?;
        let mut tmp =
            tempfile::NamedTempFile::new_in(parent).map_err(|_| "PROFILE_WRITE_FAILED")?;
        tmp.write_all(&[1])
            .and_then(|_| tmp.write_all(&nonce))
            .and_then(|_| tmp.write_all(&encrypted))
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|_| "PROFILE_WRITE_FAILED")?;
        if replace {
            tmp.persist(&self.file)
                .map_err(|_| "PROFILE_WRITE_FAILED")?;
        } else {
            tmp.persist_noclobber(&self.file)
                .map_err(|_| "PROFILE_EXISTS_OR_WRITE_FAILED")?;
        }
        #[cfg(unix)]
        fs::File::open(parent)
            .and_then(|d| d.sync_all())
            .map_err(|_| "PROFILE_WRITE_FAILED")?;
        Ok(())
    }
    pub fn check_pack(&self, pack: Pack) -> Result<(), String> {
        self.load()?.ok_or("PROFILE_REQUIRED")?;
        ensure_pack(&self.edition, &pack)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> CabinetInput {
        CabinetInput {
            name: "Cabinet fictif".into(),
            country: "CM".into(),
            currency: "XAF".into(),
            address: "Douala fictif".into(),
            registration: "DEMO".into(),
            actor: "Auditeur fictif".into(),
            mode: Mode::Local,
        }
    }
    #[test]
    fn profile_roundtrip_encrypted_and_noclobber() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profile.enc");
        let s = Store::new(path.clone(), [5; 32], Edition::Standard);
        assert!(s.load().unwrap().is_none());
        s.initialize(input()).unwrap();
        assert_eq!(s.load().unwrap().unwrap().cabinet.name, "Cabinet fictif");
        assert!(!String::from_utf8_lossy(&fs::read(&path).unwrap()).contains("Cabinet fictif"));
        assert!(s.initialize(input()).is_err());
        assert!(Store::new(path, [6; 32], Edition::Standard).load().is_err())
    }
    #[test]
    fn tampering_rejected() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("p.enc");
        let s = Store::new(p.clone(), [8; 32], Edition::Standard);
        s.initialize(input()).unwrap();
        let mut b = fs::read(&p).unwrap();
        let z = b.len() - 1;
        b[z] ^= 1;
        fs::write(p, b).unwrap();
        assert!(s.load().is_err())
    }
    #[test]
    fn blocked_modes_and_fields() {
        let mut i = input();
        i.mode = Mode::Cloud;
        assert!(i.normalize().is_err());
        let mut i = input();
        i.name = " ".into();
        assert!(i.normalize().is_err());
        let mut i = input();
        i.currency = "XOF".into();
        assert!(i.normalize().is_err())
    }
    #[test]
    fn capability_checks() {
        assert!(ensure_pack(&Edition::Standard, &Pack::Banking).is_err());
        assert!(ensure_pack(&Edition::Standard, &Pack::Insurance).is_err());
        assert!(ensure_pack(&Edition::Enterprise, &Pack::Banking).is_ok());
        let d = tempfile::tempdir().unwrap();
        let s = Store::new(d.path().join("p.enc"), [1; 32], Edition::Standard);
        assert!(s.check_pack(Pack::Syscohada).is_err());
        s.initialize(input()).unwrap();
        assert!(s.check_pack(Pack::Syscohada).is_ok());
        assert!(s.check_pack(Pack::Insurance).is_err())
    }
}
