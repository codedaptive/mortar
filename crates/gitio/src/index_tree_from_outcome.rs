//! index_tree_from_outcome: ccvcslib's answer to question 58 (`index_as_tree`) as Git::index_tree's result.

use crate::oid_from_revision::oid_from_revision;
use crate::{IndexTreeError, Oid};
use ccvcslib::IndexTreeOutcome;
use std::path::PathBuf;

/// Tree is its id; Unmerged is IndexTreeError::Unmerged with each path, in order. A tree that is not a full id is
/// oid_from_revision's refusal, as IndexTreeError::Git.
pub(crate) fn index_tree_from_outcome(outcome: IndexTreeOutcome) -> Result<Oid, IndexTreeError> {
    match outcome {
        IndexTreeOutcome::Tree(tree) => oid_from_revision(tree).map_err(IndexTreeError::Git),
        IndexTreeOutcome::Unmerged(paths) => {
            Err(IndexTreeError::Unmerged { paths: paths.into_iter().map(PathBuf::from).collect() })
        }
    }
}
