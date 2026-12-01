//! folder_tree: a folder's HEAD commit, the tree of its files as a snapshot saves them, and the files the size cap
//! left out.
//! No unit test: it only runs git and reads file sizes, and holds no decision of its own; excludes_tree builds its
//! trees (folder_excludes_tests covers their excludes), and cap_candidates, cap_refusals, cap_mismatch, empty_tree and
//! candidate_size are its decisions and have their tests.
//! The integration tests in tests/snapshot cover it through snapshot_folder, snapshot_folder_formatted and
//! folder_saved_state, in a throwaway repository:
//! - folder names left out at any depth, refused files left out as exact paths: tests/snapshot/forms_excludes.rs;
//! - build output folders and caller excludes are left out of the tree and similar names are kept, a sparse folder's
//!   tree keeps its out-of-cone files, and the folder's index and files are unchanged afterwards:
//!   tests/snapshot/sparse_excludes.rs;
//! - a new 6 MiB file is refused and listed, and is absent from the tree; a 6 MiB file already in HEAD and changed is
//!   kept with its new contents; a new file of exactly the cap is kept; a refused name holding glob characters
//!   leaves out only itself; a file new against HEAD that grows over the cap, and then is renamed, is refused and
//!   absent from the tree: tests/snapshot/caps.rs;
//! - an unborn HEAD gives UnbornHead with nothing written, and a HEAD directory replaced by a new over-cap file of
//!   the same name leaves the file refused and the directory's files gone from the tree: tests/snapshot/sizing_edges.rs;
//! - a file added between the full and the capped tree builds gives CapMismatch naming it, and leaves the earlier
//!   snapshot, log, index and refs as they were: tests/snapshot/cap_mismatch_race.rs.

use crate::cap_candidates::cap_candidates;
use crate::cap_mismatch::cap_mismatch;
use crate::cap_refusals::cap_refusals;
use crate::empty_tree::empty_tree;
use crate::excludes_tree::excludes_tree;
use crate::file_size::file_size;
use crate::{RefusedFile, SnapshotError};
use gitio::{Git, Oid};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Answers `folder`'s HEAD commit, its tree and the files the size cap refused. `git` must run in the folder (its
/// `repo` is the folder's top), since gitio's tree builds save the files of `git.repo`. The tree starts from HEAD so
/// files outside a sparse cone are kept, and leaves out the built-in folders, each folder named in `extra_folders`
/// at any depth (excludes_tree builds each tree) and each file not in HEAD whose size in bytes is over `size_cap`;
/// those files are `refused`, in git's order. HEAD's paths are listed only when some changed file is over the cap. Writes tree objects; moves no ref. A capped
/// tree that does not differ from the full tree by exactly the refused files gives CapMismatch.
pub(crate) fn folder_tree(
    git: &Git,
    folder: &Path,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<(Oid, Oid, Vec<RefusedFile>), SnapshotError> {
    let Some(head) = git.head(folder).map_err(SnapshotError::Git)?.1 else {
        return Err(SnapshotError::UnbornHead { folder: folder.to_path_buf() });
    };
    let full = excludes_tree(git, &head, extra_folders, &[])?;
    let sized = sized_changes(git, folder, &head, &full)?;
    let first = cap_refusals(&cap_candidates(&sized, None), size_cap);
    if first.is_empty() {
        return Ok((head, full, first));
    }
    let head_paths: HashSet<PathBuf> = git
        .changed_files(&empty_tree(&head).map_err(SnapshotError::Git)?, &head)
        .map_err(SnapshotError::Git)?
        .into_iter()
        .collect();
    let refused = cap_refusals(&cap_candidates(&sized, Some(&head_paths)), size_cap);
    if refused.is_empty() {
        return Ok((head, full, refused));
    }
    let capped = excludes_tree(git, &head, extra_folders, &refused)?;
    let mismatch = cap_mismatch(&refused, &git.changed_files(&full, &capped).map_err(SnapshotError::Git)?);
    if !mismatch.is_empty() {
        return Err(SnapshotError::CapMismatch { paths: mismatch });
    }
    Ok((head, capped, refused))
}

/// Each path that differs between `head` and `full` with its size, skipping those file_size gives None for.
fn sized_changes(git: &Git, folder: &Path, head: &Oid, full: &Oid) -> Result<Vec<(PathBuf, u64)>, SnapshotError> {
    let mut sized = Vec::new();
    for path in git.changed_files(head, full).map_err(SnapshotError::Git)? {
        if let Some(size) = file_size(folder, &path)? {
            sized.push((path, size));
        }
    }
    Ok(sized)
}
