//! Git::put_on_branch: point a folder's HEAD at an existing branch, under an operation label. It only runs git, so it
//! has no unit tests; tests/typed/put_on_branch.rs covers it (HEAD attached with index, files and commit kept; a
//! missing ref refused with nothing moved), and tests/typed/op_label.rs the label reaching the
//! reference-transaction hook.

use crate::label_env::label_env;
use crate::put_on_branch_request::put_on_branch_request;
use crate::text_refusal::text_refusal;
use crate::{Git, GitError, OperationLabel, RunOpts};
use std::path::Path;

impl Git {
    /// Points the HEAD of the working copy at `folder` at the existing full ref `full_ref`; files and index are
    /// untouched. A name put_on_branch_request refuses and a label label_env refuses are errors before git runs; a
    /// ref that does not exist is refused "no such ref" naming it, with nothing moved. `label`, when given, is set
    /// on the write's environment after `self.env`, so git's reference-transaction hook sees it.
    pub fn put_on_branch(&self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>) -> Result<(), GitError> {
        let (args, mut opts) = put_on_branch_request(folder, full_ref)?;
        opts.env = label_env(label)?;
        // `show-ref --verify --quiet` exits 1, printing nothing, when the ref does not exist; symbolic-ref itself
        // would point HEAD at a missing ref without complaint.
        let exists = self.run(
            &["show-ref", "--verify", "--quiet", "--end-of-options", full_ref],
            &RunOpts {
                cwd: Some(folder.to_path_buf()),
                answer_codes: vec![1],
                read_only: true,
                ..RunOpts::default()
            },
        )?;
        if exists.status == 1 {
            return Err(text_refusal("no such ref", full_ref));
        }
        self.run(&args, &opts).map(drop)
    }
}
