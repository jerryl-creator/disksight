//! A background job with progress, cancel and a result, polled by the UI.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct Task<T> {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
    finished: AtomicBool,
    result: Mutex<Option<Result<T, String>>>,
    /// What the job is doing right now.
    pub note: Mutex<String>,
    started: Instant,
}

impl<T: Send + 'static> Task<T> {
    /// Runs `f` on a new thread.
    pub fn spawn(f: impl FnOnce(&Task<T>) -> Result<T, String> + Send + 'static) -> Arc<Task<T>> {
        let t = Arc::new(Task {
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            cancel: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            result: Mutex::new(None),
            note: Mutex::new(String::new()),
            started: Instant::now(),
        });
        let t2 = t.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&t2)))
                .unwrap_or_else(|_| Err(crate::t!("internal error (see log)").into()));
            *t2.result.lock().unwrap() = Some(r);
            t2.finished.store(true, Relaxed);
        });
        t
    }
}

/// Runs `f`, turning a panic into an error, so a job that hits a bug
/// still ends (and says so) instead of showing "running" forever. The
/// panic itself is logged by the program's panic hook.
pub fn guard<T>(f: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err(std::io::Error::other(crate::t!("internal error (see log)"))))
}

impl<T> Task<T> {
    pub fn is_finished(&self) -> bool {
        self.finished.load(Relaxed)
    }
    pub fn stop(&self) {
        self.cancel.store(true, Relaxed);
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Relaxed)
    }
    pub fn fraction(&self) -> f32 {
        let t = self.total.load(Relaxed);
        if t == 0 { 0.0 } else { (self.done.load(Relaxed) as f64 / t as f64).min(1.0) as f32 }
    }
    pub fn set_note(&self, s: impl Into<String>) {
        *self.note.lock().unwrap() = s.into();
    }
    pub fn note(&self) -> String {
        self.note.lock().unwrap().clone()
    }
    pub fn elapsed_secs(&self) -> u64 {
        self.started.elapsed().as_secs()
    }
    /// Takes the result once the job has finished.
    pub fn take(&self) -> Option<Result<T, String>> {
        if self.is_finished() { self.result.lock().unwrap().take() } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_turns_a_panic_into_an_error() {
        let ok = guard(|| Ok(7));
        assert_eq!(ok.unwrap(), 7);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let r: std::io::Result<()> = guard(|| panic!("bug"));
        std::panic::set_hook(hook);
        assert!(r.unwrap_err().to_string().contains("internal error"));
    }
}
