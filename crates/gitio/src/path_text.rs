//! path_text: a path as the text ccvcslib's questions take: question 51's Listing (listing_from_query.rs), and the
//! paths of question 59 (git_tree_with_paths_answered.rs) and question 63 (git_write_blob_paths.rs).

use crate::GitError;
use std::path::Path;

/// The path as UTF-8 text, unchanged; a path that is not UTF-8 is refused (no args, no code) naming it, since
/// ccvcslib takes paths as `String`.
pub(crate) fn path_text(path: &Path) -> Result<&str, GitError> {
    path.to_str().ok_or_else(|| GitError::refusal(Vec::new(), format!("not a UTF-8 path: {path:?}")))
}
