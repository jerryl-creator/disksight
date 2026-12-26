//! Makes failures visible. The release build has no console on Windows,
//! so a crash, or a window that cannot open (no WebView2), would close the
//! app without a word. Errors go to a log file and a message box instead.

use disksight_core::{i18n, tf};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set once the window is up; before that, a failure is a failed start.
static STARTED: AtomicBool = AtomicBool::new(false);

/// Marks the window as open.
pub fn started() {
    STARTED.store(true, Ordering::Relaxed);
}

/// `%TEMP%\disksight-app.log` on Windows, `$TMPDIR/disksight-app.log` elsewhere.
pub fn log_path() -> PathBuf {
    std::env::temp_dir().join(log_name(cfg!(unix) && disksight_core::is_elevated() == Some(true)))
}

/// Root has a log of its own: a shared one would belong to whoever ran
/// first, and the other could not write to it.
fn log_name(root: bool) -> &'static str {
    if root { "disksight-app-admin.log" } else { "disksight-app.log" }
}

/// Starts the log for this run; one that grew past 1 MB starts over.
pub fn begin() {
    if std::fs::metadata(log_path()).is_ok_and(|m| m.len() > 1_000_000) {
        let _ = std::fs::remove_file(log_path());
    }
    log(&format!("start: version {}", env!("CARGO_PKG_VERSION")));
}

/// Appends a line to the log, with the time in seconds since 1970.
pub fn log(msg: &str) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

/// Logs `msg` and shows it: a message box on Windows, the terminal elsewhere.
pub fn fatal(msg: &str) {
    log(&format!("FATAL: {msg}"));
    #[cfg(windows)]
    disksight_core::message_box("DiskSight", msg);
    eprintln!("{msg}");
}

/// Every panic is logged with a backtrace. One on the main thread ends the
/// app, so it is also shown; one in a background job only ends that job.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        log(&format!("PANIC: {info}\n{bt}"));
        if std::thread::current().name() != Some("main") {
            eprintln!("{info}");
        } else if !STARTED.load(Ordering::Relaxed) {
            fatal(&start_failed(&info.to_string()));
        } else {
            fatal(&tf!("DiskSight stopped because of an internal error:\n\n{}\n\nDetails were saved to {}", info, log_path().display()));
        }
    }));
}

/// The message for a window that could not open.
pub fn start_failed(err: &str) -> String {
    let mut m = tf!("DiskSight could not open its window:\n\n{}", err);
    if cfg!(windows) {
        m.push_str("\n\n");
        m.push_str(i18n::tr(
            "DiskSight needs Microsoft Edge WebView2, which Windows 10 and 11 normally have. Install the WebView2 Runtime from microsoft.com (search for \"WebView2 Runtime\"), or use the installer (…-setup.exe), which adds it.",
        ));
    }
    m.push_str("\n\n");
    m.push_str(&tf!("Details were saved to {}", log_path().display()));
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_failed_names_the_error_and_log() {
        let m = start_failed("boom");
        assert!(m.contains("boom"));
        assert!(m.contains(&log_path().display().to_string()));
        assert_eq!(m.contains("WebView2"), cfg!(windows));
    }

    #[test]
    fn root_and_user_logs_are_apart() {
        assert_eq!(log_name(false), "disksight-app.log");
        assert_ne!(log_name(true), log_name(false));
    }
}
