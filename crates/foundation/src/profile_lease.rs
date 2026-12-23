//! Exclusive process-lifetime guard for a cabinet profile and its credential.
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    path::Path,
};

#[derive(Debug, PartialEq, Eq)]
pub enum LeaseError {
    Busy,
    Unavailable,
}

/// Keep this value alive until all access to the associated credential and
/// profile has ended. The lock file contains no secret and must not be deleted.
#[derive(Debug)]
pub struct ProfileLease {
    _file: File,
}

impl ProfileLease {
    pub fn acquire(profile: &Path) -> Result<Self, LeaseError> {
        let parent = profile.parent().ok_or(LeaseError::Unavailable)?;
        fs::create_dir_all(parent).map_err(|_| LeaseError::Unavailable)?;
        let lock_path = profile.with_extension("lock");
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // FILE_SHARE_READ | FILE_SHARE_WRITE, excluding FILE_SHARE_DELETE:
            // another handle can try the lock, but cannot unlink it while held.
            options.share_mode(0x0000_0001 | 0x0000_0002);
        }
        let file = options.open(lock_path).map_err(|_| LeaseError::Unavailable)?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(LeaseError::Busy),
            Err(TryLockError::Error(_)) => Err(LeaseError::Unavailable),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{process::Command, path::PathBuf};

    // Run in a distinct OS process through the test harness. In ordinary
    // cargo test this helper is a no-op; the parent invokes it explicitly.
    #[test]
    fn lease_child() {
        let Some(path) = std::env::var_os("AUDITOS_TEST_LEASE_PATH") else { return };
        let path = PathBuf::from(path);
        let expected = std::env::var("AUDITOS_TEST_LEASE_EXPECT").unwrap();
        match expected.as_str() {
            "busy" => assert_eq!(ProfileLease::acquire(&path).unwrap_err(), LeaseError::Busy),
            "free" => assert!(ProfileLease::acquire(&path).is_ok()),
            _ => panic!("invalid expectation"),
        }
    }

    fn run_child(path: &Path, expected: &str) {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "profile_lease::tests::lease_child", "--nocapture"])
            .env("AUDITOS_TEST_LEASE_PATH", path)
            .env("AUDITOS_TEST_LEASE_EXPECT", expected)
            .output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    }

    #[test]
    fn rejects_another_process_and_allows_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("foundation-profile-v1.enc");
        let lease = ProfileLease::acquire(&path).unwrap();
        run_child(&path, "busy");
        drop(lease);
        run_child(&path, "free");
    }

    #[test]
    fn unavailable_path_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let obstruction = dir.path().join("not-a-directory");
        fs::write(&obstruction, b"fixture").unwrap();
        assert_eq!(
            ProfileLease::acquire(&obstruction.join("profile.enc")).unwrap_err(),
            LeaseError::Unavailable
        );
    }
}
