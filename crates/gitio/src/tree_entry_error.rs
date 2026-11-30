//! TreeEntryError: why Git::tree_entry_typed found no blob id.

use crate::{EntryKind, GitError};
use std::path::PathBuf;

/// A refusal of Git::tree_entry_typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEntryError {
    /// The entry at `path` is a folder or a gitlink, named by `kind`.
    NotABlob { path: PathBuf, kind: EntryKind },
    /// Git's own failure, a path refused before git runs (empty, ending with `/` or
    /// holding a NUL), or an answer of the wrong shape.
    Git(GitError),
}

impl std::error::Error for TreeEntryError {}
