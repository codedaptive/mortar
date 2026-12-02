use crate::{RefusedPath, SaveError, SnapshotError};
use gitio::HookedCommitRefusal;
use std::path::PathBuf;

#[test]
fn save_error_shows_one_sentence_per_variant() {
    let rows = [
        (
            SaveError::HookRefused(HookedCommitRefusal {
                hook: "pre-commit",
                code: 1,
                output: "lint: out\nlint: err\n".into(),
            }),
            "the pre-commit hook refused the commit with exit code 1; no save commit was written and no branch moved",
        ),
        (
            SaveError::PathsRefused {
                paths: vec![
                    RefusedPath { path: PathBuf::from("root-new"), why: "outside the request's paths".into() },
                    RefusedPath { path: PathBuf::from("src/.env.local"), why: "matches **/.env.*".into() },
                ],
            },
            "the save is refused: root-new (outside the request's paths), src/.env.local (matches **/.env.*); \
             nothing was committed and no branch moved",
        ),
        (
            SaveError::Snapshot(SnapshotError::BadSentence { reason: "it is blank".into() }),
            "the save sentence is refused: it is blank",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "variant {error:?}");
    }
}
