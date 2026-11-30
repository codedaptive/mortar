use crate::{SaveError, SnapshotError};
use gitio::HookedCommitRefusal;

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
            SaveError::Snapshot(SnapshotError::BadSentence { reason: "it is blank".into() }),
            "the save sentence is refused: it is blank",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "variant {error:?}");
    }
}
