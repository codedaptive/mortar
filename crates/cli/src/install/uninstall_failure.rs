//! uninstall_failure: The report of an uninstall the disk failed.
//! Pure: builds the report from its arguments; uninstall_failure_tests pins its text.

use std::path::{Path, PathBuf};

use crate::report::{ExitCode, Report};

/// Exit Failure, outcome "failed": `error`, then what is left. `stuck_in` Some (the bin folder): the placed binary
/// is the program running and could neither be deleted nor moved aside, so the record is still in place and the next
/// step is to run uninstall from a copy of the binary outside that folder. Else each of `left`, the folders still on
/// disk that install's record no longer lists. With none, the record still lists what is left, so the next step is
/// the same command again; else a repeat cannot see them, so the next step is to remove the empty ones by hand.
pub fn uninstall_failure(error: &str, left: &[PathBuf], stuck_in: Option<&Path>) -> Report {
    let (lines, next): (Vec<String>, String) = match stuck_in {
        Some(bin_dir) => (
            vec!["install's record is still in place".to_string()],
            format!("run ccwuji uninstall from a copy of ccwuji.exe outside {}", bin_dir.display()),
        ),
        None if left.is_empty() => (
            vec!["install's record is still in place, so a repeat finds what is left".to_string()],
            "repeat the same command".to_string(),
        ),
        None => (
            left.iter().map(|path| format!("left, and no longer in install's record: {}", path.display())).collect(),
            "remove each folder listed that is empty; a repeat no longer sees them".to_string(),
        ),
    };
    Report {
        verb: "uninstall".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: [error.to_string()].into_iter().chain(lines).collect(),
        owner: None,
        next,
        fields: Vec::new(),
    }
}
