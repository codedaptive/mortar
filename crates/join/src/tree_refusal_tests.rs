//! tree_refusal: a folder refusal is ConflictedPathIsFolder naming its path as given; the other refusals are
//! ConflictedPathRefused naming their path (an overlap the one first in files, or none) with the refusal's Display
//! as reason; Unreadable is refused naming no path with its message; every Git passes through equal.

use crate::tree_refusal::tree_refusal;
use crate::JoinRunError;
use gitio::{GitError, TreeWithPathsAnswerError, TreeWithPathsRefusal};
use std::path::PathBuf;

fn p(path: &str) -> PathBuf {
    PathBuf::from(path)
}

/// `lib/x` comes before `lib`, so an overlap of the two must name `lib/x`.
fn files() -> Vec<PathBuf> {
    vec![p("src/a.rs"), p("my \"odd\" file.txt"), p("lib/x"), p("lib")]
}

#[test]
fn a_folder_refusal_is_conflicted_path_is_folder_naming_its_path() {
    let rows = [
        (TreeWithPathsRefusal::FolderInFrom { path: p("src/a.rs") }, p("src/a.rs")),
        (TreeWithPathsRefusal::FolderInBase { path: p("lib") }, p("lib")),
        (TreeWithPathsRefusal::FolderInFrom { path: p("my \"odd\" file.txt") }, p("my \"odd\" file.txt")),
    ];
    for (refusal, want) in rows {
        let mapped = tree_refusal(TreeWithPathsAnswerError::Refused(refusal), &files());
        let JoinRunError::ConflictedPathIsFolder { path } = mapped else { panic!("want ConflictedPathIsFolder: {mapped:?}") };
        assert_eq!(path, want);
    }
}

#[test]
fn a_path_refusal_or_unreadable_answer_is_conflicted_path_refused() {
    let rows = [
        (
            TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Overlap { folder: p("lib"), inner: p("lib/x") }),
            Some(p("lib/x")),
            "not usable paths (one is a folder holding the other): \"lib\" and \"lib/x\"",
        ),
        (
            TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Overlap { folder: p("doc"), inner: p("doc/y") }),
            None,
            "not usable paths (one is a folder holding the other): \"doc\" and \"doc/y\"",
        ),
        (
            TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::NotAsStored { path: p("/abs") }),
            Some(p("/abs")),
            "not a usable path (not as git stores it: a leading '/', or an empty, '.' or '..' part): \"/abs\"",
        ),
        (
            TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Unusable { path: p("") }),
            Some(p("")),
            "not a usable path (empty): \"\"",
        ),
        (
            TreeWithPathsAnswerError::Unreadable { message: "write-tree answered no tree id".to_string() },
            None,
            "write-tree answered no tree id",
        ),
    ];
    for (error, path, reason) in rows {
        let mapped = tree_refusal(error, &files());
        let JoinRunError::ConflictedPathRefused { path: got, reason: why } = mapped else {
            panic!("want ConflictedPathRefused: {mapped:?}")
        };
        assert_eq!((got, why), (path, reason.to_string()));
    }
}

#[test]
fn every_git_failure_passes_through_equal_even_with_no_code_and_no_args() {
    let rows = [
        (vec!["ls-tree".to_string()], Some(128), "fatal: bad tree\n"),
        (vec!["update-index".to_string()], None, "killed"),
        (Vec::new(), None, "git could not be run"),
    ];
    for (args, code, stderr) in rows {
        let error = GitError { args: args.clone(), code, stderr: stderr.to_string() };
        let mapped = tree_refusal(TreeWithPathsAnswerError::Git(error), &files());
        let JoinRunError::Git(passed) = mapped else { panic!("a git failure must stay Git: {mapped:?}") };
        assert_eq!(passed, GitError { args, code, stderr: stderr.to_string() });
    }
}
