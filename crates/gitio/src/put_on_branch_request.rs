//! put_on_branch_request: the git run that points a folder's HEAD at a branch.

use crate::text_refusal::text_refusal;
use crate::usable_ref_arg::usable_ref_arg;
use crate::{GitError, RunOpts};
use std::ffi::OsString;
use std::path::Path;

/// `symbolic-ref --end-of-options HEAD <full_ref>` in `folder`, a write: it moves HEAD alone, leaving the index, the
/// files and the commit HEAD resolves to as they were. Refused before running: a name usable_ref_arg refuses, and one
/// not under `refs/`, which is not a full ref name.
pub(crate) fn put_on_branch_request(folder: &Path, full_ref: &str) -> Result<(Vec<OsString>, RunOpts), GitError> {
    usable_ref_arg("ref name", full_ref)?;
    if !full_ref.starts_with("refs/") {
        return Err(text_refusal("not a full ref name", full_ref));
    }
    Ok((
        ["symbolic-ref", "--end-of-options", "HEAD", full_ref].map(OsString::from).to_vec(),
        RunOpts {
            cwd: Some(folder.to_path_buf()),
            ..RunOpts::default()
        },
    ))
}
