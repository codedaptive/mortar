//! Git::snapshot_tree_excluding: save a folder's files as a tree without touching its index. It asks ccvcslib's
//! question 57 (`files_as_tree`) and converts the revision to an Oid; its exclude conversion is tested in
//! excludes_for_vcs_tests.rs.

use crate::excludes_for_vcs::excludes_for_vcs;
use crate::oid_from_revision::oid_from_revision;
use crate::{Exclude, Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// The tree of every file in the folder (`self.repo`, which must be its working copy's top) that git does not
    /// ignore, starting from `base` so files outside a sparse cone are kept, with `excludes` left out while the files
    /// are taken: nothing under one is read, and every entry `base` holds under an excluded folder stays as `base` has
    /// it. Writes objects; moves no ref; the folder's index is untouched. A `base` that is not a full id, an exclude
    /// with an empty, `.` or `..` part, a leading or trailing `/` or a NUL, and a folder that is not the top are
    /// errors with no code, before anything is written: the exclude refusal names its text, the base and not-top
    /// refusals carry ccvcslib's message ("not a revision id", "not the top of a working copy").
    pub fn snapshot_tree_excluding(&self, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError> {
        oid_from_revision(GitVcs::default().files_as_tree(
            &self.repo,
            &Revision(base.as_str().to_string()),
            &excludes_for_vcs(excludes),
        )?)
    }
}
