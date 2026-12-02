//! hooked_squash_commit: the squash commit made through Git::commit_with_hooks, and the message the hooks left
//! checked to read back as Wuji wrote it.
//! No unit test: it runs git and the hooks; hooked_message_reads_back_tests covers its read-back decision, and
//! tests/squash_zit/commit_hook_cases.rs covers it in a throwaway repository:
//! a_refusing_hook_stops_the_squash_and_moves_nothing,
//! a_killed_hook_stops_the_squash_and_moves_nothing,
//! a_commit_msg_hook_that_drops_the_trailers_is_unreadable_and_moves_nothing,
//! a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing,
//! a_commit_msg_hook_that_adds_a_malformed_old_change_id_is_committed and
//! a_commit_msg_edit_is_committed_and_a_repeat_is_same.

use crate::squash::{hooked_message_reads_back, HookedCommitSquashError, SquashError};
use gitio::{Git, HookedCommitOutcome, Oid};
use oplog::{pick_mortar_trailers, MORTAR_CHANGE_ID_KEY};

/// Commits `tree` with `origin` as its only parent and `composed` as its message through Git::commit_with_hooks
/// (author and committer None), and returns the commit and the message the hooks left. A refusing hook is
/// Refused, nothing committed. A Change-Id in the hooked message that is not a change ID, of the spelling oplog's
/// pick reads (Wuji-Change-Id, or the old Mortar-Change-Id only when no Wuji one is there), is Unreadable naming
/// Wuji-Change-Id; a pair of `trailers` that is not the last value of its key, or request lines that do
/// not read back as `requests`, is Unreadable naming that part, the hooked commit left unreachable. A git failure
/// is SquashError::Git.
pub(crate) fn hooked_squash_commit(
    git: &Git,
    tree: &Oid,
    origin: &Oid,
    composed: &str,
    trailers: &[(String, String)],
    requests: &[String],
) -> Result<(Oid, String), HookedCommitSquashError> {
    let outcome =
        git.commit_with_hooks(tree, std::slice::from_ref(origin), composed, None, None).map_err(SquashError::Git)?;
    let (commit, hooked) = match outcome {
        HookedCommitOutcome::Refused(refusal) => return Err(HookedCommitSquashError::Refused(refusal)),
        HookedCommitOutcome::Committed { commit, message } => (commit, message),
    };
    let pairs = git.trailers(&hooked).map_err(SquashError::Git)?;
    if pick_mortar_trailers(&pairs).is_err() {
        return Err(HookedCommitSquashError::Unreadable { part: MORTAR_CHANGE_ID_KEY.to_string(), message: hooked });
    }
    if let Err(part) = hooked_message_reads_back(trailers, &pairs, requests, &hooked) {
        return Err(HookedCommitSquashError::Unreadable { part, message: hooked });
    }
    Ok((commit, hooked))
}
