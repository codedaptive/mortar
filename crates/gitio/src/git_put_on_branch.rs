//! Git::put_on_branch: point a folder's HEAD at an existing branch, under an operation label. It asks ccvcslib's
//! question 53 (`put_on_branch`) in the folder; tests/typed/op_label.rs covers the label reaching the
//! reference-transaction hook.

use crate::label_for_vcs::label_for_vcs;
use crate::{Git, GitError, OperationLabel};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// Points the HEAD of the working copy at `folder` at the existing full ref `full_ref`; files and index are
    /// untouched. Refused before git moves anything, in this order: a label ccvcslib does not set ("label not
    /// allowed"), a name not starting with `refs/` ("not a full ref name"), one holding a NUL or line break, and a
    /// ref that does not exist ("no such ref: <full_ref>"). `label`, when given, is set on the write's environment,
    /// so git's reference-transaction hook sees it.
    pub fn put_on_branch(&self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>) -> Result<(), GitError> {
        Ok(GitVcs::default().put_on_branch(folder, full_ref, label_for_vcs(label).as_ref())?)
    }
}
