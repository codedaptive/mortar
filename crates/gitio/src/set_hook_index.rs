//! set_hook_index: read a tree into the temporary index Git::commit_hooks gives its hooks. It only runs git, so it
//! has no unit tests; tests/typed/commit_hooks.rs covers it.

use crate::read_sparse_flag::read_sparse_flag;
use crate::set_index_request::set_index_request;
use crate::sparse_reapply_requests::sparse_reapply_requests;
use crate::{Git, GitError, Oid};
use std::path::Path;

/// Reads `tree` into the index `git`'s env names in GIT_INDEX_FILE, from `folder`. A bare repository gets the
/// read-tree only, whatever core.sparseCheckout says: it has no work tree to be sparse. A worktree's sparse setting is
/// read first; after the read-tree, a sparse folder (core.sparseCheckout true) gets `sparse-checkout reapply`, which,
/// right after a read-tree with no stat info, marks every tracked path outside the cone skip-worktree without writing
/// any file, so a hook's `git status` shows none of them deleted. Runs on gitio's own runner, since only it takes
/// `git`'s env: ccvcslib's set_index has no temporary-index form. A failing run is its GitError: the read-tree on an
/// unknown object or one that is not a tree, the config read on an exit other than 0 or 1, the reapply on any
/// non-zero exit; a config answer that is not a bool is a refusal with no exit.
pub(crate) fn set_hook_index(git: &Git, folder: &Path, tree: &Oid, bare: bool) -> Result<(), GitError> {
    let (args, opts) = set_index_request(folder, tree)?;
    if bare {
        return git.run(&args, &opts).map(drop);
    }
    let [flag, reapply] = sparse_reapply_requests(folder)?;
    let sparse = read_sparse_flag(&git.run(&flag.0, &flag.1)?)?;
    git.run(&args, &opts)?;
    if sparse {
        git.run(&reapply.0, &reapply.1)?;
    }
    Ok(())
}
