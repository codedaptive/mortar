//! classify_conflicted: what a resolve's first run does with one conflicted path, from gitio's typed tree_entry
//! answer for it. classify_conflicted_tests covers the rules that run no gitio code; tests/join_rit/classify.rs a
//! real tree at the path, tests/resolution/unusual_paths.rs a failed read. Another type, and a commit naming another
//! path, are not reached by a real git and have no test.

use crate::conflicted_entry::ConflictedEntry;
use gitio::{EntryKind, GitError, Oid, TreeEntryError};
use std::path::Path;

/// A blob at `file` is Write, no entry is Absent and a NotABlob refusal of kind Commit naming `file` is Gitlink.
/// Any other NotABlob (a folder, another type or another path) is returned as the GitError gitio's From gives it,
/// and a Git refusal as its GitError unchanged.
pub(crate) fn classify_conflicted(
    file: &Path,
    entry: Result<Option<Oid>, TreeEntryError>,
) -> Result<ConflictedEntry, GitError> {
    match entry {
        Ok(Some(_)) => Ok(ConflictedEntry::Write),
        Ok(None) => Ok(ConflictedEntry::Absent),
        Err(TreeEntryError::NotABlob { path, kind: EntryKind::Commit }) if path == file => {
            Ok(ConflictedEntry::Gitlink)
        }
        Err(error) => Err(GitError::from(error)),
    }
}
