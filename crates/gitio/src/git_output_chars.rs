//! Git::output_chars: how many characters one git read writes. It turns the query into a ccvcslib Listing with
//! listing_from_query (listing_from_query_tests.rs), each revision resolved by ccvcslib's question 1
//! (`resolve_revision`) in `folder`, then asks question 51 (`listing_size`) in `folder`. No integration case;
//! listing_from_query_tests covers the conversion.

use crate::listing_from_query::listing_from_query;
use crate::usable_worktree_path::usable_worktree_path;
use crate::{BaselineQuery, Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// The characters git writes to stdout for `query` run in `folder`: bytes that are not UTF-8 continuation bytes,
    /// counted as they are read and never held whole. Each revision is first resolved to its commit's id in `folder`;
    /// one that names no commit (a name starting with '-' included) is an error naming it, with no code. Refused with
    /// no code before git starts: an empty folder, and what listing_from_query refuses (a range not `<base>..<tip>`, a
    /// revision that is empty or holds ':' or a NUL, a path that is empty or not UTF-8, a Status with paths);
    /// ccvcslib refuses a path holding a NUL or starting with '-', also with no code. A non-zero exit is git's error,
    /// never 0.
    pub fn output_chars(&self, folder: &Path, query: &BaselineQuery) -> Result<u64, GitError> {
        usable_worktree_path(folder)?;
        let vcs = GitVcs::default();
        Ok(vcs.listing_size(
            folder,
            listing_from_query(query, |name| {
                vcs.resolve_revision(folder, name)?
                    .ok_or_else(|| GitError::refusal(Vec::new(), format!("not a revision: {name:?}")))
            })?,
        )?)
    }
}
