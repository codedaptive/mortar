//! BaselineQuery: which git read Git::output_chars counts. A declaration only; listing_from_query_tests exercises it.

use std::path::PathBuf;

/// One git read whose output is counted. Where a variant has `paths`, each is a literal path (no globs, no pathspec
/// magic) relative to the folder the query runs in; none means the whole tree. Each revision is resolved to its
/// commit's id in that folder before git runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BaselineQuery {
    /// `git log -p <base>..<tip> -- <paths>`: the commits of a revision range, each with its patch.
    LogPatches {
        /// A range written `<base>..<tip>`, each side a revision.
        range: String,
        /// Paths limiting the commits and patches shown.
        paths: Vec<PathBuf>,
    },
    /// `git diff <a> <b> -- <paths>`: the patch between two revisions.
    Diff {
        /// The revision diffed from.
        a: String,
        /// The revision diffed to.
        b: String,
        /// Paths limiting the patch.
        paths: Vec<PathBuf>,
    },
    /// `git diff HEAD -- <paths>`: the patch from HEAD to the folder's files, staged and unstaged.
    DiffHead {
        /// Paths limiting the patch.
        paths: Vec<PathBuf>,
    },
    /// `git status --long`: the whole working copy's status as a person reads it.
    Status {
        /// Must be empty: the status listing takes no paths, and a query with any is refused.
        paths: Vec<PathBuf>,
    },
}
