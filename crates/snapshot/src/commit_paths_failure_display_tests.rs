use crate::{CommitPathsError, CommitPathsFailure};
use gitio::HookedCommitRefusal;
use std::path::PathBuf;

#[test]
fn commit_paths_failure_shows_one_sentence_per_variant() {
    let rows = [
        (
            CommitPathsFailure::HookRefused(HookedCommitRefusal {
                hook: "pre-commit",
                code: 1,
                output: "lint: out\nlint: err\n".into(),
            }),
            "the pre-commit hook refused the commit with exit code 1; no commit was written",
        ),
        (
            CommitPathsFailure::Paths(CommitPathsError::NotAdded { path: PathBuf::from("ignored.txt") }),
            "the path \"ignored.txt\" is on disk but git ignores it, so it is not in the folder's tree; \
             no commit was written",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "variant {error:?}");
    }
}
