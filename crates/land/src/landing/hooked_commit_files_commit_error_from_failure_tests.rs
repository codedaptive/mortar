//! From<CommitPathsFailure>: Paths comes back inside CommitFiles(Paths), HookRefused as Refused, each unchanged.

use crate::landing::{CommitFilesError, HookedCommitFilesCommitError};
use gitio::HookedCommitRefusal;
use snapshot::{CommitPathsError, CommitPathsFailure};
use std::path::PathBuf;

#[test]
fn a_commit_paths_failure_becomes_commit_files_paths_or_refused() {
    let paths = HookedCommitFilesCommitError::from(CommitPathsFailure::Paths(CommitPathsError::Absolute {
        path: PathBuf::from("/etc/passwd"),
    }));
    let HookedCommitFilesCommitError::CommitFiles(CommitFilesError::Paths(CommitPathsError::Absolute { path })) = paths
    else {
        panic!("expected CommitFiles(Paths(Absolute)), got {paths:?}");
    };
    assert_eq!(path, PathBuf::from("/etc/passwd"), "Paths row");

    for (hook, code, output) in [("commit-msg", 1, "out\nbad message\n"), ("pre-commit", 137, "")] {
        let refused = HookedCommitFilesCommitError::from(CommitPathsFailure::HookRefused(HookedCommitRefusal {
            hook,
            code,
            output: output.to_string(),
        }));
        let HookedCommitFilesCommitError::Refused(refusal) = refused else {
            panic!("expected Refused for {hook}, got {refused:?}");
        };
        assert_eq!(refusal.hook, hook, "HookRefused row {hook}");
        assert_eq!(refusal.code, code, "HookRefused row {hook}");
        assert_eq!(refusal.output, output, "HookRefused row {hook}");
    }
}
