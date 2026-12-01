//! Exclude: one path Git::snapshot_tree_excluding leaves out of a folder's tree.
//! No sibling unit tests: plain data; its conversion to ccvcslib's kind is tested in excludes_for_vcs_tests.rs.

/// A path left out while a folder's files are taken (SPEC-gitio, Step 2, `snapshot_tree_excluding`). Both kinds are literal:
/// no character in them is a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exclude {
    /// A folder named by one or more path parts (`target`, `build/out`), at the top and at any depth, with
    /// everything under it. A file of that name is taken.
    Folder(String),
    /// One exact path from the top, and never the paths under a folder of that name.
    Path(String),
}
