//! hooked_save_commit: the hook step save and save_from_snapshot pass to save_snapshot_onto: commit the tree through
//! Git::commit_with_hooks, and commit it again with the Mortar trailers when commit-msg dropped or changed them.
//! No unit test: it runs git and the hooks; keeps_save_trailers is its decision and has its tests. The integration
//! cases are listed in save.rs (tests/snapshot/forms_save.rs).

use crate::keeps_save_trailers::keeps_save_trailers;
use crate::{SaveError, SnapshotError};
use gitio::{Git, HookedCommitOutcome, Oid};

/// Writes the commit of `tree` with the one parent `parent` once the pre-commit and commit-msg hooks pass on it
/// (Git::commit_with_hooks, with `message`), and answers it. A refusing hook is HookRefused, with no commit written;
/// a failing git run is Snapshot(Git).
///
/// A commit-msg hook may drop or change the Mortar trailers `pairs`. When the hooked commit's message no longer
/// carries exactly them (keeps_save_trailers), the tree is committed again on `parent` with the message as the hook
/// left it and the trailers added with Git::with_trailers, and that commit is answered; the hooked one is left
/// unreachable. They are not added unconditionally because git's default trailer rule compares a new trailer only
/// with the last one, so a message that still carries them would get all three again.
pub(crate) fn hooked_save_commit(
    git: &Git,
    tree: &Oid,
    parent: &Oid,
    message: String,
    pairs: &[(String, String)],
) -> Result<Oid, SaveError> {
    let parents = std::slice::from_ref(parent);
    let (commit, text) = match git.commit_with_hooks(tree, parents, &message, None, None).map_err(SnapshotError::Git)? {
        HookedCommitOutcome::Committed { commit, message } => (commit, message),
        HookedCommitOutcome::Refused(refusal) => return Err(SaveError::HookRefused(refusal)),
    };
    if keeps_save_trailers(&git.trailers(&text).map_err(SnapshotError::Git)?, pairs) {
        return Ok(commit);
    }
    let message = git.with_trailers(&text, pairs).map_err(SnapshotError::Git)?;
    Ok(git.commit_tree(tree, parents, &message, None, None).map_err(SnapshotError::Git)?)
}
