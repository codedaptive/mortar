//! Git::worktree_add: add a worktree with an empty folder. It asks ccvcslib's question 64
//! (`make_empty_working_copy`) in the repository, the short branch name given as its full `refs/heads/` ref, after
//! making the folder's missing parents and setting aside an existing empty folder, which git accepts and question 64
//! refuses. Its tests are ZITs (tests/typed/worktree_add.rs): it makes folders and runs git.

use crate::path_from_repo::path_from_repo;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::fs;
use std::path::Path;

impl Git {
    /// Adds a worktree at `path` on `commit`, creating the branch `branch` (a short name, such as `topic`) there when
    /// given, else detached. The folder is left holding only `.git`: set its sparse paths with `sparse_set`, which
    /// fills it, or fill it whole with `worktree_fill`. A relative `path` is taken from this Git's repository folder.
    /// Every missing parent folder of `path` is made first; one that cannot be made is an error naming it, with no
    /// worktree added (folders already made stay). An existing empty folder at `path` is used, as git uses it: it is
    /// removed before ccvcslib runs and put back, empty, when the add fails. Anything else already at `path` (a
    /// folder holding files, a file, a link) is left as it is and is the error "into already exists". A `path` that
    /// is not UTF-8, and a branch name that is empty, starts with '-' or holds a NUL or a line break, are errors before
    /// git runs; any other name git rejects is git's own error.
    pub fn worktree_add(&self, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError> {
        let into = path_from_repo(&self.repo, path);
        if let Some(parent) = into.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                GitError::refusal(Vec::new(), format!("cannot make folder {}: {error}", parent.display()))
            })?;
        }
        let set_aside = is_empty_folder(&into) && fs::remove_dir(&into).is_ok();
        let added = GitVcs::default().make_empty_working_copy(
            &self.repo,
            &into,
            &Revision(commit.as_str().to_string()),
            branch.map(|name| format!("refs/heads/{name}")).as_deref(),
        );
        if added.is_err() && set_aside {
            // Best effort: the caller finds the empty folder as it was; the add's own error is the answer.
            let _ = fs::create_dir(&into);
        }
        Ok(added?)
    }
}

/// Whether `path` is a folder (not a link to one) with nothing in it.
fn is_empty_folder(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_dir())
        && fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none())
}
