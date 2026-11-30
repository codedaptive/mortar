use ccvcslib::{HooksFolder, VcsError, VcsFailure};
use std::path::PathBuf;

use crate::hooks_path_configured_from_vcs::hooks_path_configured_from_vcs;

/// A row's expected answer: the configured value, or the error's code and stderr.
type Want = Result<Option<&'static str>, (Option<i32>, &'static str)>;

#[test]
fn reads_each_answer() {
    let folder = |configured: Option<&str>| {
        Ok(HooksFolder { folder: PathBuf::from("/r/.git/hooks"), configured: configured.map(str::to_string) })
    };
    let failed = |message: &str| {
        Err(VcsError::Failed(VcsFailure { message: message.into(), exit_status: Some(128) }))
    };
    let other = "fatal: bad config line 1 in file .git/config\n";
    let rows: [(&str, Result<HooksFolder, VcsError>, Want); 6] = [
        ("unset", folder(None), Ok(None)),
        ("set", folder(Some("../hooks")), Ok(Some("../hooks"))),
        ("empty", failed("fatal: The empty string is not a valid path\n"), Ok(Some(""))),
        ("another 128", failed(other), Err((Some(128), other))),
        ("not a working copy", Err(VcsError::NotAWorkingCopy), Err((Some(128), "fatal: not a git repository"))),
        (
            "same words, no exit code",
            Err(VcsError::Failed(VcsFailure {
                message: "fatal: The empty string is not a valid path".into(),
                exit_status: None,
            })),
            Err((None, "fatal: The empty string is not a valid path")),
        ),
    ];
    for (name, answer, want) in rows {
        let got = hooks_path_configured_from_vcs(answer).map_err(|e| (e.code, e.stderr));
        let want = want.map(|v| v.map(str::to_string)).map_err(|(code, err)| (code, err.to_string()));
        assert_eq!(got, want, "{name}");
    }
}
