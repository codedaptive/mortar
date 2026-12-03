//! saved_list: the saved list from each changed path's kind before and after (SPEC-snapshot WO-snapshot-3, "What was
//! saved"). Its tests are in saved_list_tests.rs.

use crate::{SavedChange, SavedPath};
use gitio::PathKind;
use std::path::PathBuf;

/// Each entry is a path with its kind in the parent's tree and in the new tree. A File or Gitlink on both sides is
/// Modified, only in the new tree Added, only in the parent's Deleted; a Folder counts as absent, since the saved
/// list names files (a file replaced by a folder is Deleted, its new files come as their own entries). An entry with
/// a file on neither side is dropped. The list is sorted by the path's bytes, git's path order, so `src/a.b` comes
/// before `src/a/b`.
pub(crate) fn saved_list(entries: Vec<(PathBuf, Option<PathKind>, Option<PathKind>)>) -> Vec<SavedPath> {
    let mut saved: Vec<SavedPath> = entries
        .into_iter()
        .filter_map(|(path, before, after)| {
            let change = match (is_file(before), is_file(after)) {
                (true, true) => SavedChange::Modified,
                (false, true) => SavedChange::Added,
                (true, false) => SavedChange::Deleted,
                (false, false) => return None,
            };
            Some(SavedPath { path, change })
        })
        .collect();
    saved.sort_by(|a, b| a.path.as_os_str().as_encoded_bytes().cmp(b.path.as_os_str().as_encoded_bytes()));
    saved
}

fn is_file(kind: Option<PathKind>) -> bool {
    matches!(kind, Some(PathKind::File | PathKind::Gitlink))
}
