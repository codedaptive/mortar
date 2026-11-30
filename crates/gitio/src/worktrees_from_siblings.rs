//! worktrees_from_siblings: ccvcslib's answer to question 38 (`sibling_working_copies`) as gitio's Worktrees.

use crate::oid_from_revision::oid_from_revision;
use crate::{GitError, Worktree};
use ccvcslib::SiblingWorkingCopy;
use std::path::{Path, PathBuf};

/// One Worktree per sibling, in order, path = root, head = revision, branch kept. ccvcslib's reader leaves a bare
/// entry (git's `bare` line) with neither revision nor branch, and every other entry has a revision, so `bare` is
/// "no revision and no branch"; `detached` is "no branch", so a bare entry is detached too. `prunable` is the root gone from disk
/// (`exists` says false); `locked` is the root, as `resolve` gives it, being one of `locked` (the resolved roots
/// whose worktree carries git's lock marker), so a root spelled two ways still matches. A revision that is not a
/// full id is oid_from_revision's refusal.
pub(crate) fn worktrees_from_siblings(
    siblings: Vec<SiblingWorkingCopy>,
    exists: impl Fn(&Path) -> bool,
    resolve: impl Fn(&Path) -> PathBuf,
    locked: &[PathBuf],
) -> Result<Vec<Worktree>, GitError> {
    siblings
        .into_iter()
        .map(|sibling| {
            let bare = sibling.revision.is_none() && sibling.branch.is_none();
            Ok(Worktree {
                head: sibling.revision.map(oid_from_revision).transpose()?,
                detached: sibling.branch.is_none(),
                bare,
                branch: sibling.branch,
                locked: locked.contains(&resolve(&sibling.root)),
                prunable: !exists(&sibling.root),
                path: sibling.root,
            })
        })
        .collect()
}
