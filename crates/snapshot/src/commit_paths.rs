//! commit_paths: one commit of a parent's tree with some named paths set as the folder has them, made by
//! Git::commit_with_hooks so the folder's commit hooks run as `git commit` would, and the folder's index set for
//! those paths.
//! No unit test: it runs git and the hooks and reads the file system; outside_path is its pure decision and has its
//! tests. Integration tests cover it, each in a throwaway repository. In tests/snapshot/forms_commit_paths.rs:
//! - an added and a changed path in one commit with the given parent and message, the index set for them:
//!   commit_paths_added_and_changed_paths_set_index;
//! - a commit-msg rewrite is the commit's message: commit_paths_uses_commit_msg_rewrite;
//! - a refusing pre-commit stops it with its exit code and output, no commit written, no ref moved and the index as
//!   it was, and a pre-commit killed by a signal gives 128 plus the signal:
//!   commit_paths_refusing_pre_commit, commit_paths_pre_commit_killed_by_signal;
//! - Same runs no hook: commit_paths_same_runs_no_hook;
//! - a path that is not UTF-8 is refused as Git with no commit, ref or index change:
//!   commit_paths_refuses_non_utf8_path_as_git.
//!
//! In tests/snapshot/commit_paths_cases.rs:
//! - an added, a changed and a deleted path, a path under target/ and a file over the default size cap in one commit
//!   with the given parent and message, the index set for them:
//!   commit_paths_added_changed_deleted_and_explicit_excluded_files;
//! - unnamed worktree and staged edits kept out of the commit and left in the worktree and the index:
//!   commit_paths_preserves_unnamed_worktree_and_index_edits;
//! - Same writes no commit, ref, index or op log entry, and in that test no object, as every file of the folder is
//!   already stored: commit_paths_same_leaves_refs_head_index_and_objects_unchanged;
//! - an absolute path, a `..` part and a symlinked ancestor refused with nothing written:
//!   commit_paths_refuses_absolute, commit_paths_refuses_parent_part, commit_paths_refuses_symlink_ancestor;
//! - Committed moves no ref and writes no op log entry:
//!   commit_paths_committed_moves_no_refs_and_writes_no_oplog_entry;
//! - an ignored named file is NotAdded with no commit: commit_paths_refuses_ignored_named_file_without_a_commit;
//! - a refusing commit-msg stops it with no commit and the index as it was:
//!   commit_paths_refusing_commit_msg_writes_no_commit;
//! - in a sparse folder, a named new file outside the cone committed, its index entry set and not skip-worktree,
//!   and the file left on disk as it was: commit_paths_named_new_file_outside_cone_is_committed_and_kept.

use crate::git_path_text::git_path_text;
use crate::outside_path::outside_path;
use crate::set_index_paths::set_index_paths;
use crate::symlinked_ancestor::symlinked_ancestor;
use crate::{CommitPathsError, CommitPathsFailure, CommitPathsOutcome};
use gitio::{Git, GitError, HookedCommitOutcome, Oid, TreeEntryError, TreeWithPathsAnswerError};
use std::path::{Path, PathBuf};

/// Writes one commit whose tree is `parent`'s with each of `paths` (relative to `folder`) as the folder has it:
/// added or changed to the file's contents, a symlink as a symlink, removed when absent from the folder. Its one
/// parent is `parent`. Git runs rooted at `folder` (Git::new), which must be the folder's top. No size cap and no
/// excludes apply: the caller named the paths. Objects only: no ref moves and no op is logged; the caller's op moves
/// its ref to the commit.
///
/// Every path is checked before git runs, and refused with nothing written when it is absolute (Absolute), has a
/// `..` part (ParentPart), or has a symlinked folder on the way to it (ThroughSymlink, or Ancestor when that folder
/// cannot be looked at); the path's own last part may be a symlink. Each UTF-8 path then goes to git with '/'
/// separators (git_path_text), on every platform; a path that is not UTF-8 goes as it is, and gitio refuses it as Git.
/// The folder is then hashed by gitio's
/// snapshot_tree_excluding, starting from `parent`, with no excludes: it hashes every non-ignored file of the folder
/// and writes a blob for each the object store does not yet hold, even when the answer is Same, since gitio has no
/// step that hashes only the named paths. A path list tree_with_paths_answered refuses is Paths; a path that is not
/// UTF-8 is Git, refused before the commit. A named path on disk that the hashed tree lacks (git ignores it) is
/// NotAdded, with no commit written.
///
/// A tree equal to `parent`'s answers Same: no commit, no hook run, and the index is left as it was. Otherwise
/// Git::commit_with_hooks runs the pre-commit and commit-msg hooks as `git commit` would, on the commit's tree and
/// `message`, and writes the commit with the message commit-msg leaves. The folder's index entries for exactly the
/// named paths are then set to the commit's (IndexNotSet when that fails); every other index entry keeps its staged
/// content and no file is touched. With `parent` at HEAD, the named paths show as staged against HEAD until the
/// caller moves HEAD's branch to the commit.
///
/// Errors: HookRefused, carrying gitio's HookedCommitRefusal, when a hook refuses: no commit was written and the
/// index was not touched. Every other error is Paths with the CommitPathsError named above; an answer from git that
/// gitio cannot read (Unreadable) is Git.
pub fn commit_paths(
    folder: &Path,
    parent: &Oid,
    paths: &[PathBuf],
    message: &str,
) -> Result<CommitPathsOutcome, CommitPathsFailure> {
    let git = Git::new(folder);
    check_paths(folder, paths)?;
    // A path that is not UTF-8 is passed on as it is, so gitio refuses it as Git before the commit.
    let git_paths: Vec<PathBuf> =
        paths.iter().map(|path| git_path_text(path).map_or_else(|| path.clone(), PathBuf::from)).collect();
    let parent_tree = git.commit_info(parent).map_err(CommitPathsError::Git)?.tree;
    let from = git.snapshot_tree_excluding(parent, &[]).map_err(CommitPathsError::Git)?;
    // Runs before refuse_not_added, so a path it refuses (empty, '/'-ended, a '.' part) is Paths, not NotAdded.
    let tree = git.tree_with_paths_answered(&parent_tree, &from, &git_paths).map_err(tree_answer_error)?;
    for (path, git_path) in paths.iter().zip(&git_paths) {
        refuse_not_added(&git, folder, &from, path, git_path)?;
    }
    if tree == parent_tree {
        return Ok(CommitPathsOutcome::Same);
    }
    let commit = commit_hooked(&git, &tree, parent, message)?;
    set_index_paths(&git, folder, &tree, &git_paths)
        .map_err(|error| CommitPathsError::IndexNotSet { commit: commit.clone(), error })?;
    Ok(CommitPathsOutcome::Committed { commit, tree })
}

/// Maps tree_with_paths_answered's error: a refused path list is Paths, an unreadable answer or a git failure is Git.
fn tree_answer_error(error: TreeWithPathsAnswerError) -> CommitPathsError {
    match error {
        TreeWithPathsAnswerError::Refused(refusal) => CommitPathsError::Paths(refusal),
        TreeWithPathsAnswerError::Unreadable { message } => {
            CommitPathsError::Git(GitError::refusal(Vec::new(), message))
        }
        TreeWithPathsAnswerError::Git(error) => CommitPathsError::Git(error),
    }
}

/// Writes the commit of `tree` with the one parent `parent` and `message` through Git::commit_with_hooks; a hook's
/// refusal is HookRefused, a git failure is Git.
fn commit_hooked(git: &Git, tree: &Oid, parent: &Oid, message: &str) -> Result<Oid, CommitPathsFailure> {
    match git
        .commit_with_hooks(tree, std::slice::from_ref(parent), message, None, None)
        .map_err(CommitPathsError::Git)?
    {
        HookedCommitOutcome::Committed { commit, .. } => Ok(commit),
        HookedCommitOutcome::Refused(refusal) => Err(CommitPathsFailure::HookRefused(refusal)),
    }
}

/// Refuses the first of `paths` that is absolute, has a `..` part (outside_path) or has a symlinked folder on the way
/// to it under `folder` (symlinked_ancestor).
fn check_paths(folder: &Path, paths: &[PathBuf]) -> Result<(), CommitPathsFailure> {
    for path in paths {
        if let Some(refusal) = outside_path(path) {
            return Err(refusal.into());
        }
        symlinked_ancestor(folder, path)?;
    }
    Ok(())
}

/// NotAdded when `path` is on disk (lstat: a symlink counts whatever it points at) and `from` has no entry for it,
/// looked up in `from` as `git_path` (the same path with '/' separators). A folder or gitlink entry in `from` counts
/// as present, so tree_with_paths_answered refuses a folder typed (FolderInFrom) and takes a gitlink.
fn refuse_not_added(
    git: &Git,
    folder: &Path,
    from: &Oid,
    path: &Path,
    git_path: &Path,
) -> Result<(), CommitPathsError> {
    if std::fs::symlink_metadata(folder.join(path)).is_err() {
        return Ok(());
    }
    match git.tree_entry_typed(from, git_path) {
        Ok(Some(_)) | Err(TreeEntryError::NotABlob { .. }) => Ok(()),
        Ok(None) => Err(CommitPathsError::NotAdded { path: path.to_path_buf() }),
        Err(TreeEntryError::Git(error)) => Err(CommitPathsError::Git(error)),
    }
}
