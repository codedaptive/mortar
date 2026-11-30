//! Git::ls_remote: list a remote's refs. It asks ccvcslib's question 49 (`remote_refs`) in the repository and converts
//! the values with ref_list_from_values (ref_list_from_values_tests.rs).

use crate::ref_list_from_values::ref_list_from_values;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The remote's refs matching `patterns` as (oid, refname), in git's order; every ref git lists for the remote,
    /// HEAD included when git lists it, when `patterns` is empty. Git matches a pattern against the tail of a refname
    /// by whole path parts (`main` lists `refs/heads/main`). An annotated tag is listed as its own (tag object) id;
    /// git's peeled `<refname>^{}` lines are not listed. Empty when nothing matches. A remote that is empty, starts
    /// with '-' or holds a NUL, and a pattern starting with '-', are errors with no code before git runs; an unknown
    /// remote is git's error (code 128).
    pub fn ls_remote(&self, remote: &str, patterns: &[String]) -> Result<Vec<(Oid, String)>, GitError> {
        ref_list_from_values(GitVcs::default().remote_refs(&self.repo, remote, patterns)?)
    }
}
