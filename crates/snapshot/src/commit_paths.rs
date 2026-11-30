//! commit_paths: one commit of a parent's tree with some named paths set as the folder has them, made by
//! Git::commit_with_hooks so the folder's commit hooks run as `git commit` would, and the folder's index set for
//! those paths. commit_paths_with_hooks without the git parameter. Its body is commit_paths_through with a hook step
//! that runs Git::commit_with_hooks.
//! No unit test: it runs git and the hooks and reads the file system; outside_path is its pure decision and has its
//! tests. The integration tests in tests/snapshot/forms_commit_paths.rs cover it, in a throwaway repository:
//! - an added and a changed path in one commit with the given parent and message, the index set for them:
//!   commit_paths_added_and_changed_paths_set_index;
//! - a commit-msg rewrite is the commit's message: commit_paths_uses_commit_msg_rewrite;
//! - a refusing pre-commit stops it with its exit code and output, no commit written and the index as it was, and a
//!   pre-commit killed by a signal gives 128 plus the signal:
//!   commit_paths_refusing_pre_commit, commit_paths_pre_commit_killed_by_signal;
//! - Same runs no hook: commit_paths_same_runs_no_hook;
//! - a path that is not UTF-8 is refused as Git with no commit, ref or index change:
//!   commit_paths_refuses_non_utf8_path_as_git;
//! - an absolute path is refused as Paths: commit_paths_refuses_absolute_path.

use crate::commit_paths_through::commit_paths_through;
use crate::{CommitPathsError, CommitPathsFailure, CommitPathsOutcome};
use gitio::{Git, HookedCommitOutcome, Oid};
use std::path::{Path, PathBuf};

/// Writes one commit of `parent`'s tree with each of `paths` (relative to `folder`) as the folder has it, as
/// commit_paths_with_hooks does, with git rooted at `folder` (Git::new), which must be the folder's top. The paths
/// are checked, the tree built and Same answered as there. Otherwise Git::commit_with_hooks runs the pre-commit and
/// commit-msg hooks on the commit's tree and `message` and writes the commit with its one parent `parent` and the
/// message commit-msg leaves; the folder's index entries for exactly the named paths are then set to the commit's
/// (IndexNotSet when that fails). Objects only: no ref moves and no op is logged.
///
/// Errors: HookRefused when a hook refuses: no commit was written and the index was not touched. Every other error
/// is Paths with the CommitPathsError commit_paths_with_hooks names.
pub fn commit_paths(
    folder: &Path,
    parent: &Oid,
    paths: &[PathBuf],
    message: &str,
) -> Result<CommitPathsOutcome, CommitPathsFailure> {
    let git = Git::new(folder);
    commit_paths_through(&git, folder, parent, paths, message, |git, tree, parent, message| {
        let parents = std::slice::from_ref(parent);
        match git.commit_with_hooks(tree, parents, message, None, None).map_err(CommitPathsError::Git)? {
            HookedCommitOutcome::Committed { commit, .. } => Ok(commit),
            HookedCommitOutcome::Refused(refusal) => Err(CommitPathsFailure::HookRefused(refusal)),
        }
    })
}
