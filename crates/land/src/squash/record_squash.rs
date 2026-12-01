//! record_squash: a composed squash committed through the hooks and, unless it repeats the squash already at its
//! ref, moved onto that ref by one op.
//! No unit test: it runs git, the hooks and the op log; same_squash_tests and squash_applied_tests cover its
//! decisions. In a throwaway repository, squash_with_commit_hooks records every clean squash here, covered by
//! tests/squash_zit/squash_cases.rs, message_cases.rs, commit_hook_cases.rs, resquash.rs and
//! tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::{
    hooked_squash_commit, same_squash, squash_applied, squash_op, HookedCommitSquashError, Squash, SquashAnswer,
    SquashDraft, SquashError,
};
use gitio::{Git, Oid};
use oplog::{apply, new_op_id, unix_now};

/// Commits `tree` on `origin` with the draft's message through hooked_squash_commit (its Refused and Unreadable
/// pass through, before any ref or op). The prior squash with the same tree, parent and hooked message answers
/// Same: that prior commit, no ref, no op, the hooked commit left unreachable. Otherwise one op by `actor` moves
/// the squash ref from the prior commit (or from absent) to the hooked commit: Made. A git or op-log failure is
/// a SquashError, as Squash.
pub(crate) fn record_squash(
    git: &Git,
    tree: &Oid,
    origin: &Oid,
    source: Oid,
    actor: &str,
    draft: SquashDraft,
) -> Result<SquashAnswer, HookedCommitSquashError> {
    let SquashDraft { refname, prior, change_id, trailers, composed, requests } = draft;
    let (commit, hooked) = hooked_squash_commit(git, tree, origin, &composed, &trailers, &requests)?;
    if let Some(prior) = prior.as_ref().filter(|prior| same_squash(&prior.info, tree, origin, &hooked)) {
        return Ok(SquashAnswer::Same(Squash { commit: prior.commit.clone(), change_id, source, requests }));
    }
    let common = git.common_dir().map_err(SquashError::Git)?;
    let op = squash_op(&refname, prior.as_ref().map(|prior| &prior.commit), &commit, new_op_id(), actor, unix_now());
    squash_applied(apply(git, &common, &op))?;
    Ok(SquashAnswer::Made(Squash { commit, change_id, source, requests }))
}
