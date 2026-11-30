//! count_empty: the number of empty commits in a range, for replay_in's check of git's native replay.

use crate::replay_git::ReplayGit;
use gitio::{GitError, Oid};

/// Counts the commits of `base..tip` whose tree equals their first parent's tree; a root commit is not empty.
/// replay_in compares the count in what git's replay made with the count in the source range: some gits' replay
/// (2.46.0) keeps a commit the replay made empty, which join's rule drops.
pub(crate) fn count_empty(git: &impl ReplayGit, base: &Oid, tip: &Oid) -> Result<usize, GitError> {
    let mut empty = 0;
    for commit in git.rev_list(base, tip)? {
        let info = git.commit_info(&commit)?;
        if let Some(parent) = info.parents.first() {
            if git.commit_info(parent)?.tree == info.tree {
                empty += 1;
            }
        }
    }
    Ok(empty)
}
