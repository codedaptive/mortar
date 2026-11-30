//! EntryKind: the type of a tree entry that is not a blob.

/// The git type of an entry that is not a blob: `commit` for a gitlink (a submodule), `tree` for a folder, and Other
/// for any other type name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// A gitlink: git's `commit`.
    Commit,
    /// A folder: git's `tree`.
    Tree,
    /// Any other type name. Git::tree_entry_typed never answers it: ccvcslib's kinds are files, folders and nested
    /// repositories.
    Other(String),
}
