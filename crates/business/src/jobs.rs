//! Cooperative import/analytics cancellation. A commit barrier resolves cancellation races.
use super::Result;
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicU64, AtomicU8, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
pub struct JobControl {
    state: AtomicU8,
    processed: AtomicU64,
    started: Instant,
}
impl Default for JobControl {
    fn default() -> Self {
        Self::new()
    }
}
impl JobControl {
    pub fn new() -> Self {
        Self {
            state: AtomicU8::new(0),
            processed: AtomicU64::new(0),
            started: Instant::now(),
        }
    }
    pub fn cancel(&self) -> bool {
        self.state
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
    pub fn status(&self) -> serde_json::Value {
        serde_json::json!({"processed":self.processed.load(Ordering::Acquire),"state":match self.state.load(Ordering::Acquire){0=>"running",1=>"cancel_requested",_=>"committing"}})
    }
    fn check(&self) -> Result<()> {
        if self.state.load(Ordering::Acquire) == 1 {
            return Err("JOB_CANCELLED".into());
        }
        if self.state.load(Ordering::Acquire) == 0
            && self.started.elapsed() > Duration::from_secs(1800)
        {
            return Err("JOB_TIMEOUT".into());
        }
        Ok(())
    }
}
thread_local! {static CURRENT:RefCell<Option<Arc<JobControl>>>=const{RefCell::new(None)};}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        CURRENT.with(|c| c.replace(None));
    }
}
pub fn with_job<T>(job: Arc<JobControl>, f: impl FnOnce() -> Result<T>) -> Result<T> {
    CURRENT.with(|c| -> Result<()> {
        if c.borrow().is_some() {
            return Err("JOB_NESTED".into());
        }
        c.replace(Some(job));
        Ok(())
    })?;
    let _guard = Guard;
    checkpoint(0)?;
    f()
}
pub(crate) fn checkpoint(n: u64) -> Result<()> {
    CURRENT.with(|c| {
        if let Some(job) = c.borrow().as_ref() {
            job.check()?;
            job.processed.fetch_add(n, Ordering::Relaxed);
        }
        Ok(())
    })
}
pub(crate) fn commit_barrier() -> Result<()> {
    CURRENT.with(|c| {
        if let Some(job) = c.borrow().as_ref() {
            job.check()?;
            job.state
                .compare_exchange(0, 2, Ordering::AcqRel, Ordering::Acquire)
                .map_err(|_| "JOB_CANCELLED")?;
        }
        Ok(())
    })
}
