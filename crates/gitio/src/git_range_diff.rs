//! Git::range_diff: what changed between the reviewed and the new version of a series. It asks ccvcslib's question 45
//! (`series_comparison`) in the repository with one base for both series; the text needs no conversion. No gitio
//! test calls it.

use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, SeriesRange, Vcs};

impl Git {
    /// git's range-diff of `base..reviewed` against `base..new`, with no colour, as text for a reviewer: bytes that
    /// are not UTF-8 show as U+FFFD.
    pub fn range_diff(&self, base: &Oid, reviewed: &Oid, new: &Oid) -> Result<String, GitError> {
        let base = Revision(base.as_str().to_string());
        Ok(GitVcs::default().series_comparison(
            &self.repo,
            SeriesRange { base: base.clone(), tip: Revision(reviewed.as_str().to_string()) },
            SeriesRange { base, tip: Revision(new.as_str().to_string()) },
        )?)
    }
}
