use ccvcslib::{CommitHook, HookedCommit, Revision};

use crate::hooked_commit_outcome_from_vcs::hooked_commit_outcome_from_vcs;
use crate::{HookedCommitOutcome, HookedCommitRefusal, Oid};

const ID: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn converts_hooked_commits() {
    let cases = [
        (
            "committed",
            HookedCommit::Committed { commit: Revision(ID.into()), message: "edited\n\nTrailer: kept\n".into() },
            Some(HookedCommitOutcome::Committed {
                commit: Oid::parse(ID).unwrap(),
                message: "edited\n\nTrailer: kept\n".into(),
            }),
        ),
        (
            "pre-commit refused",
            HookedCommit::Refused { hook: CommitHook::PreCommit, exit: 3, output: "out\nerr\n".into() },
            Some(HookedCommitOutcome::Refused(HookedCommitRefusal {
                hook: "pre-commit",
                code: 3,
                output: "out\nerr\n".into(),
            })),
        ),
        (
            "commit-msg killed",
            HookedCommit::Refused { hook: CommitHook::CommitMsg, exit: 137, output: String::new() },
            Some(HookedCommitOutcome::Refused(HookedCommitRefusal {
                hook: "commit-msg",
                code: 137,
                output: String::new(),
            })),
        ),
        ("commit not an id", HookedCommit::Committed { commit: Revision("abc".into()), message: "m".into() }, None),
    ];
    for (name, hooked, expected) in cases {
        let actual = hooked_commit_outcome_from_vcs(hooked);
        match expected {
            Some(outcome) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), outcome, "{name}"),
            None => assert_eq!(actual.expect_err(name).code, None, "{name}"),
        }
    }
}
