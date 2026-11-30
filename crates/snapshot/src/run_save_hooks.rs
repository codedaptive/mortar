//! run_save_hooks: the hook step save_with_hooks and save_from_snapshot_with_hooks pass to save_snapshot_onto: run
//! the commit hooks on the tree and the built message, then write the commit with the message the hooks leave and
//! the Mortar trailers kept.
//! No unit test: it runs git and the hooks; keeps_save_trailers is its decision and has its tests. The integration
//! cases are listed in save_with_hooks.rs (tests/snapshot/save_cases.rs) and save_from_snapshot_with_hooks.rs
//! (tests/snapshot/save_from_snapshot_cases.rs).

use crate::keeps_save_trailers::keeps_save_trailers;
use crate::{SaveHooksError, SnapshotError};
use gitio::{CommitHooksOutcome, Git, Oid};

/// Runs the pre-commit and commit-msg hooks on `tree` and `message` (Git::commit_hooks), then writes the commit of
/// `tree` with the one parent `parent` and the message commit-msg leaves (Git::commit_tree), and answers it. A
/// refusing hook is HookRefused, with no commit written; a failing git run is Snapshot(Git).
///
/// A commit-msg hook may drop or change the Mortar trailers `pairs`, so they are added again with
/// Git::with_trailers when the hook's message no longer carries exactly them (keeps_save_trailers). They are not
/// added unconditionally because git's default trailer rule compares a new trailer only with the last one, so a
/// message that still carries them would get all three again.
pub(crate) fn run_save_hooks(
    git: &Git,
    tree: &Oid,
    parent: &Oid,
    message: String,
    pairs: &[(String, String)],
) -> Result<Oid, SaveHooksError> {
    let text = match git.commit_hooks(tree, &message).map_err(SnapshotError::Git)? {
        CommitHooksOutcome::Message(text) => text,
        CommitHooksOutcome::Refused(refusal) => return Err(SaveHooksError::HookRefused(refusal)),
    };
    let text = if keeps_save_trailers(&git.trailers(&text).map_err(SnapshotError::Git)?, pairs) {
        text
    } else {
        git.with_trailers(&text, pairs).map_err(SnapshotError::Git)?
    };
    Ok(git.commit_tree(tree, std::slice::from_ref(parent), &text, None, None).map_err(SnapshotError::Git)?)
}
