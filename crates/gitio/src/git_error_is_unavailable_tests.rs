use ccvcslib::{Stop, VcsError, VcsFailure};

use crate::GitError;

#[test]
fn is_unavailable_only_for_the_unavailable_conversion() {
    let cases = [
        ("unavailable", GitError::from(VcsError::Unavailable), true),
        (
            "stopped",
            GitError::from(VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: Vec::new() }),
            true,
        ),
        ("not a working copy", GitError::from(VcsError::NotAWorkingCopy), false),
        (
            "same text with an exit code",
            GitError::from(VcsError::Failed(VcsFailure {
                message: "git could not be run".into(),
                exit_status: Some(1),
            })),
            false,
        ),
        (
            "same text with args",
            GitError { args: vec!["version".into()], code: None, stderr: "git could not be run".into() },
            false,
        ),
        ("other refusal text", GitError::refusal(Vec::new(), "not a revision id"), false),
        ("text with a trailing newline", GitError::refusal(Vec::new(), "git could not be run\n"), false),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_unavailable(), expected, "{name}");
    }
}
