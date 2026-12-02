//! remove_plan_file: Removes one file of uninstall's plan, moving the placed binary aside where Windows will not
//! delete it (SPEC-platforms, Install and uninstall on Windows).
//! No sibling test: it touches the disk. The install integration tests cover it through uninstall_in.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::{env, process};

use crate::report::Report;

use super::{move_aside, uninstall_failure, InstallItem, InstallPaths};

/// Why a moved binary is still on disk, and what to do about it.
const MOVED_NOTE: &str = "Windows does not delete a running program; delete it once this run ends";

/// Ok(None): `path` is removed. On Windows, when `path` is the placed binary (`paths.ccwuji`) and the delete is
/// refused (PermissionDenied: it is the program running), it is renamed into `std::env::temp_dir()` (move_aside):
/// Ok(Some) the "moved" item. Else Err the failure report; install's record is still in place. When the placed
/// binary could not be moved either, the report sends uninstall to a copy outside `paths.bin_dir`.
pub fn remove_plan_file(path: &Path, paths: &InstallPaths) -> Result<Option<InstallItem>, Report> {
    let error = match fs::remove_file(path) {
        Ok(()) => return Ok(None),
        Err(error) => error,
    };
    let cannot = format!("cannot remove {}: {error}", path.display());
    if !(cfg!(windows) && path == paths.ccwuji && error.kind() == ErrorKind::PermissionDenied) {
        return Err(uninstall_failure(&cannot, &[], None));
    }
    let temp_dir = env::temp_dir();
    match move_aside(path, &temp_dir, process::id()) {
        Ok(to) => Ok(Some(InstallItem {
            action: "moved".to_string(),
            path: path.to_path_buf(),
            to: Some(to),
            note: MOVED_NOTE.to_string(),
        })),
        Err(moved) => Err(uninstall_failure(
            &format!("{cannot}; cannot move it into {}: {moved}", temp_dir.display()),
            &[],
            Some(&paths.bin_dir),
        )),
    }
}
