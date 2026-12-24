//! "A new version is out": asks GitHub at most once a day for the number of
//! the latest release, and shows it. Nothing is downloaded or installed.
//!
//! The interface makes the request (the web view already has HTTPS); this
//! side decides whether one is due, checks the answer and remembers it. The
//! answer is only ever used as a version number: the page opened is fixed.

use crate::settings;
use serde::Serialize;
use std::collections::HashMap;

const PAGE: &str = "https://github.com/jerryl-creator/disksight/releases/latest";
const DAY: u64 = 86_400;

#[derive(Serialize)]
pub struct Update {
    /// The user's setting (on unless switched off).
    on: bool,
    /// Ask GitHub now. The time is already saved, so a failed request isn't
    /// repeated until tomorrow.
    ask: bool,
    /// A newer version found by this or an earlier look.
    newer: Option<String>,
}

/// "v1.2.3" or "1.2.3" as numbers; anything else (pre-releases too) is None.
fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.strip_prefix('v').unwrap_or(s).split('.');
    let mut next = || {
        let p = parts.next()?;
        (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse().ok())?
    };
    let v = [next()?, next()?, next()?];
    parts.next().is_none().then_some(v)
}

/// `found` without its "v", when it is a newer version than `current`.
fn newer(found: &str, current: &str) -> Option<String> {
    let f = version(found)?;
    (f > version(current)?).then(|| format!("{}.{}.{}", f[0], f[1], f[2]))
}

/// A day has passed since the last look (or the clock was set back).
fn due(last: Option<u64>, now: u64) -> bool {
    last.is_none_or(|l| now < l || now - l >= DAY)
}

fn status(s: &HashMap<String, String>, now: u64, current: &str) -> Update {
    let on = s.get("updates").is_none_or(|v| v != "off");
    Update {
        on,
        ask: on && due(s.get("update_checked").and_then(|v| v.parse().ok()), now),
        newer: s.get("update_latest").filter(|_| on).and_then(|v| newer(v, current)),
    }
}

/// What to show and whether to ask now; notes the time if so.
pub fn start() -> Update {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut u = status(&settings::load(), now, env!("CARGO_PKG_VERSION"));
    // If the time can't be saved, don't ask: it would ask at every start.
    if u.ask && settings::set("update_checked", &now.to_string()).is_err() {
        u.ask = false;
    }
    u
}

/// Remembers the release `tag` GitHub answered with; the version if newer.
pub fn found(tag: &str) -> Option<String> {
    let v = version(tag)?;
    let _ = settings::set("update_latest", &format!("{}.{}.{}", v[0], v[1], v[2]));
    newer(tag, env!("CARGO_PKG_VERSION"))
}

/// Opens the download page in the browser.
pub fn open_page() -> Result<(), String> {
    // A browser must not run as root: show the address instead.
    if cfg!(unix) && disksight_core::is_elevated() == Some(true) {
        return Err(PAGE.into());
    }
    let program = if cfg!(windows) { "explorer" } else { "xdg-open" };
    std::process::Command::new(program).arg(PAGE).spawn().map(|_| ()).map_err(|_| PAGE.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_plain_versions_count() {
        assert_eq!(newer("v0.12.0", "0.11.0").as_deref(), Some("0.12.0"));
        assert_eq!(newer("0.11.10", "0.11.9").as_deref(), Some("0.11.10"));
        for same_or_bad in ["v0.11.0", "v0.10.9", "v0.12.0-rc.1", "0.12", "0.12.0.1", "", "v", "0.+12.0", "<b>9.9.9</b>", "99999999999.0.0"] {
            assert_eq!(newer(same_or_bad, "0.11.0"), None, "{same_or_bad}");
        }
    }

    #[test]
    fn asks_once_a_day_and_never_when_off() {
        let s = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<HashMap<_, _>>();
        let now = 10 * DAY;
        assert!(status(&s(&[]), now, "0.11.0").ask);
        let just = (now - 60).to_string();
        assert!(!status(&s(&[("update_checked", &just)]), now, "0.11.0").ask);
        assert!(status(&s(&[("update_checked", &(now - DAY).to_string())]), now, "0.11.0").ask);
        assert!(status(&s(&[("update_checked", &(now + 5).to_string())]), now, "0.11.0").ask);
        // The last answer is still shown in between, but not when off.
        let seen = [("update_checked", just.as_str()), ("update_latest", "0.12.0")];
        assert_eq!(status(&s(&seen), now, "0.11.0").newer.as_deref(), Some("0.12.0"));
        assert_eq!(status(&s(&seen), now, "0.12.0").newer, None);
        let off = status(&s(&[("updates", "off"), ("update_latest", "0.12.0")]), now, "0.11.0");
        assert!(!off.on && !off.ask && off.newer.is_none());
    }
}
