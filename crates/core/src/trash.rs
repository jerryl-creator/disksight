//! Move a file or folder to the OS trash / Recycle Bin (recoverable).
//! [`plan`] is the dry run; [`apply`] performs it.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Plan {
    pub path: PathBuf,
    pub size: u64,
    pub files: u64,
    pub problems: Vec<String>,
}

impl Plan {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
    pub fn describe(&self) -> String {
        let mut s = crate::tf!("Move to trash: {}\n{} in {} file(s). Recoverable from the trash.",
            self.path.display(),
            crate::units::human(self.size),
            self.files
        );
        if let Some(n) = note() {
            s.push_str("\n! ");
            s.push_str(n);
        }
        for p in &self.problems {
            s.push_str("\n✗ ");
            s.push_str(p);
        }
        s
    }
}

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Set when DiskSight runs as root for a user: the trash is then root's,
/// and the user would look for the files in their own in vain.
pub fn note() -> Option<&'static str> {
    #[cfg(unix)]
    if crate::userdirs::invoker().is_some() {
        return Some(crate::t!("DiskSight is running as administrator: this goes to the administrator's (root's) trash, not to yours. To have it in your own trash, start DiskSight normally."));
    }
    None
}

/// Dry run. Refuses filesystem roots, the home folder and what holds it
/// (as administrator, also the home of the user who started the app).
pub fn plan(path: &Path, size: u64, files: u64) -> Plan {
    let mut problems = Vec::new();
    if path.parent().is_none() || path.components().count() <= 1 {
        problems.push(crate::t!("refusing to trash a filesystem root").into());
    }
    if home().into_iter().chain([crate::userdirs::home()]).any(|h| h.starts_with(path)) {
        problems.push(crate::t!("refusing to trash your home folder").into());
    }
    if std::fs::symlink_metadata(path).is_err() {
        problems.push(crate::t!("path no longer exists").into());
    }
    Plan {
        path: path.to_path_buf(),
        size,
        files,
        problems,
    }
}

pub fn apply(plan: &Plan) -> Result<(), String> {
    if !plan.ok() {
        return Err(plan.problems.join("; "));
    }
    ::trash::delete(&plan.path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_roots() {
        assert!(!plan(Path::new("/"), 0, 0).ok());
        if let Some(h) = home() {
            assert!(!plan(&h, 0, 0).ok());
            assert!(!plan(h.parent().unwrap(), 0, 0).ok(), "the folder holding it");
        }
    }
}
