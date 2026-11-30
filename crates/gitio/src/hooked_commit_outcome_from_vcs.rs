//! hooked_commit_outcome_from_vcs: ccvcslib's answer to question 74 (`commit_with_hooks`) as gitio's
//! HookedCommitOutcome.

use crate::oid_from_revision::oid_from_revision;
use crate::{GitError, HookedCommitOutcome, HookedCommitRefusal};
use ccvcslib::{CommitHook, HookedCommit};

/// Committed keeps its message and reads its commit as an Oid (a text that is not an id is `Oid::parse`'s refusal);
/// Refused names its hook "pre-commit" or "commit-msg" and keeps the exit code and output.
pub(crate) fn hooked_commit_outcome_from_vcs(hooked: HookedCommit) -> Result<HookedCommitOutcome, GitError> {
    Ok(match hooked {
        HookedCommit::Committed { commit, message } => {
            HookedCommitOutcome::Committed { commit: oid_from_revision(commit)?, message }
        }
        HookedCommit::Refused { hook, exit, output } => HookedCommitOutcome::Refused(HookedCommitRefusal {
            hook: match hook {
                CommitHook::PreCommit => "pre-commit",
                CommitHook::CommitMsg => "commit-msg",
            },
            code: exit,
            output,
        }),
    })
}
