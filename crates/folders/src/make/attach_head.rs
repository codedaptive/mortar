//! Points a folder's HEAD at its branch through gitio's put_on_branch, unlabelled.
//! No unit test: it only runs git. tests/support/assert_ordinary.rs, used by tests/folders/make.rs, repeat.rs and
//! attempts_make.rs, checks each folder made is listed on its branch at the expected commit and that its HEAD names
//! that branch.

use std::path::Path;

use gitio::Git;

use super::FolderError;

/// Points `folder`'s HEAD at `refs/heads/<branch>` through Git::put_on_branch, with no operation label. gitio's
/// worktree_add can only create a branch or detach, and every folder's branch already exists (made first through
/// oplog::apply, or there before), so the folder is added detached at the branch's commit and then attached here.
pub(crate) fn attach_head(git: &Git, folder: &Path, branch: &str) -> Result<(), FolderError> {
    git.put_on_branch(folder, &format!("refs/heads/{branch}"), None).map_err(FolderError::Git)
}
