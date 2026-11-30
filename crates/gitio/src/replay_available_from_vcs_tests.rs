use crate::replay_available_from_vcs::replay_available_from_vcs;
use crate::GitError;
use ccvcslib::{VcsError, VcsFailure};

#[test]
fn converts_replay_answers() {
    let failed = |message: &str, exit_status| VcsError::Failed(VcsFailure { message: message.into(), exit_status });
    let error = |code, stderr: &str| GitError { args: Vec::new(), code, stderr: stderr.into() };
    let cases = [
        ("present", Ok(true), Ok(true)),
        ("missing", Ok(false), Ok(false)),
        ("129 without usage", Err(failed("usage: git <command>", Some(129))), Ok(false)),
        ("other exit", Err(failed("fatal: broken", Some(128))), Err(error(Some(128), "fatal: broken"))),
        ("exit 0 with no usage", Err(failed("no usage", None)), Err(error(None, "no usage"))),
        (
            "not a working copy",
            Err(VcsError::NotAWorkingCopy),
            Err(error(Some(128), "fatal: not a git repository")),
        ),
        ("unavailable", Err(VcsError::Unavailable), Err(error(None, "git could not be run"))),
    ];
    for (name, answer, expected) in cases {
        assert_eq!(replay_available_from_vcs(answer), expected, "{name}");
    }
}
