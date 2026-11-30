//! commit_paths_with_hooks: one commit of a parent's tree with some named paths set as the folder has them, with the
//! folder's commit hooks run as `git commit` would, and the folder's index set for those paths. Called by land's
//! commit_files_with_hooks (the integration folder) and cli's `mr commit-files` (a zone folder, run_commit_files_zone).
//! Its body is commit_paths_through with a hook step that runs Git::commit_hooks, then Git::commit_tree.
//! No unit test: it runs git and the hooks and reads the file system; outside_path is its pure decision and has its
//! tests. The integration tests in tests/snapshot/commit_paths_cases.rs cover it, in a throwaway repository:
//! - an added, a changed and a deleted path, a path under target/ and a file over the default size cap in one commit
//!   with the given parent and message, the index set for them:
//!   commit_paths_added_changed_deleted_and_explicit_excluded_files;
//! - unnamed worktree and staged edits kept out of the commit and left in the worktree and the index:
//!   commit_paths_preserves_unnamed_worktree_and_index_edits;
//! - Same writes no commit, ref, index or op log entry, and in that test no object, as every file of the folder is
//!   already stored (snapshot_tree_excluding writes a blob for each file the object store lacks, even on Same):
//!   commit_paths_same_leaves_refs_head_index_and_objects_unchanged;
//! - an absolute path, a `..` part and a symlinked ancestor refused with nothing written:
//!   commit_paths_refuses_absolute, commit_paths_refuses_parent_part, commit_paths_refuses_symlink_ancestor;
//! - Committed moves no ref and writes no op log entry:
//!   commit_paths_committed_moves_no_refs_and_writes_no_oplog_entry;
//! - an ignored named file is NotAdded with no commit: commit_paths_refuses_ignored_named_file_without_a_commit;
//! - a refusing pre-commit stops it with its output and leaves the index and commits as they were:
//!   hooks_refusing_pre_commit_stops_commit_paths_with_its_output_and_leaves_index_and_commits;
//! - a refusing commit-msg stops it with no commit and the index as it was:
//!   hooks_refusing_commit_msg_stops_commit_paths_without_a_commit;
//! - a commit-msg rewrite is the commit's message: hooks_commit_msg_rewrite_is_commit_paths_commit_message.

use crate::commit_paths_through::commit_paths_through;
use crate::{CommitPathsError, CommitPathsHooksError, CommitPathsOutcome};
use gitio::{CommitHooksOutcome, Git, Oid};
use std::path::{Path, PathBuf};

/// Writes one commit whose tree is `parent`'s with each of `paths` (relative to `folder`) as the folder has it:
/// added or changed to the file's contents, a symlink as a symlink, removed when absent from the folder. Its one
/// parent is `parent`. `git` must be rooted at the folder's top (`git.repo` is `folder`). No size cap and no
/// excludes apply: the caller named the paths. Objects only: no ref moves and no op is logged; the caller's op moves
/// its ref to the commit.
///
/// Every path is checked before git runs, and refused with nothing written when it is absolute (Absolute), has a
/// `..` part (ParentPart), or has a symlinked folder on the way to it (ThroughSymlink, or Ancestor when that folder
/// cannot be looked at); the path's own last part may be a symlink. The folder is then hashed by gitio's
/// snapshot_tree_excluding, starting from `parent`, with no excludes: it hashes every non-ignored file of the folder
/// and writes a blob for each the object store does not yet hold, even when the answer is Same, since gitio has no
/// step that hashes only the named paths. A path list tree_with_paths_answered refuses is Paths; a path that is not
/// UTF-8 is Git, refused before the commit. A named path on disk that the hashed tree lacks (git ignores it) is
/// NotAdded, with no commit written.
///
/// A tree equal to `parent`'s answers Same: no commit, no hook run, and the index is left as it was. Otherwise the
/// pre-commit and commit-msg hooks run as `git commit` would, on the commit's tree and `message`; the commit's
/// message is the one commit-msg leaves. The commit is then written and the folder's index entries for exactly the
/// named paths are set to the commit's (IndexNotSet when that fails); every other index entry keeps its staged
/// content and no file is touched. With `parent` at HEAD, the named paths show as staged against HEAD until the
/// caller moves HEAD's branch to the commit.
///
/// Errors: HookRefused when a hook refuses: no commit was written and the index was not touched. Every other error
/// is Paths with the CommitPathsError named above.
pub fn commit_paths_with_hooks(
    git: &Git,
    folder: &Path,
    parent: &Oid,
    paths: &[PathBuf],
    message: &str,
) -> Result<CommitPathsOutcome, CommitPathsHooksError> {
    commit_paths_through(git, folder, parent, paths, message, |git, tree, parent, message| {
        let text = match git.commit_hooks(tree, message).map_err(CommitPathsError::Git)? {
            CommitHooksOutcome::Message(text) => text,
            CommitHooksOutcome::Refused(refusal) => return Err(CommitPathsHooksError::HookRefused(refusal)),
        };
        Ok(git.commit_tree(tree, std::slice::from_ref(parent), &text, None, None).map_err(CommitPathsError::Git)?)
    })
}
