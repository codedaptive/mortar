//! save: commit a folder's files on its branch, with the request's change ID and the folder's commit hooks run as
//! `git commit` would, and set its index to them; save_with_hooks with folder-name excludes and the commit made by
//! Git::commit_with_hooks. Its body is save_through with the excludes as folder names and hooked_save_commit as the
//! hook step. The commit's parents are always [HEAD].
//! No unit test: it runs git and the hooks and holds no decision of its own; save_with_hooks.rs lists the decisions
//! it shares through save_through, all with their tests.
//! The integration tests in tests/snapshot/forms_save.rs, in a throwaway repository, cover:
//! - a first save's commit has parent HEAD, the subject and each Mortar trailer once, moves HEAD and leaves
//!   `git status` clean: save_first_commit_has_trailers_and_clean_status;
//! - a folder name in `extra_folders` is left out at any depth: save_excludes_folder_names_at_any_depth;
//! - a refusing pre-commit or commit-msg stops the save with its name, exit code and output, and leaves the branch,
//!   HEAD, the index and the commits as they were but keeps the snapshot its snapshot step wrote:
//!   save_refusing_pre_commit, save_refusing_commit_msg;
//! - a commit-msg rewrite of the subject is the commit's message: save_commit_msg_rewrites_subject;
//! - a commit-msg that drops the trailers still gets each once, and the next save reuses the change ID:
//!   save_restores_dropped_trailers_and_reuses_change_id.

use crate::excludes::Excludes;
use crate::hooked_save_commit::hooked_save_commit;
use crate::save_through::save_through;
use crate::{SaveError, SaveOutcome, SnapshotTarget};
use std::path::Path;

/// Saves `folder`'s files as a commit on its branch, as save_with_hooks does, with two differences: the tree leaves
/// out each folder named in `extra_folders` at any depth (as snapshot_folder does) in place of git pathspecs, and
/// the commit is made by Git::commit_with_hooks, which runs the pre-commit and commit-msg hooks on the saved tree and
/// the built message and writes the commit with the message commit-msg leaves. When commit-msg dropped or changed
/// Mortar-Change-Id, Mortar-Request or Mortar-Zone, the tree is committed again with them added to the hook's
/// message, and that commit is the save's. Every run uses git from PATH in `folder`, which must be the folder's top.
///
/// Errors: HookRefused when a hook refuses: no save commit was written, no branch moved, no save op was logged and
/// the folder's index is as it was; a snapshot step that wrote keeps its snapshot ref and its op. Every other error
/// is Snapshot, as save_with_hooks names them. The caller holds the lock and runs oplog::recover.
pub fn save(
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SaveOutcome, SaveError> {
    save_through(folder, target, sentence, Excludes::Folders(extra_folders), size_cap, hooked_save_commit)
        .map(|saved| saved.outcome)
}
