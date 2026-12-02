//! Git::worktree_list: the repository's worktrees. It asks ccvcslib's question 38 (`sibling_working_copies`) in the
//! repository, derives each entry's flags (worktrees_from_siblings), then answers each path on Windows in Windows'
//! form (windows_form). tests/typed/worktrees.rs covers the reads from disk: a worktree recorded with a relative path,
//! and one whose folder is gone.

use crate::windows_form::windows_form;
use crate::worktrees_from_siblings::worktrees_from_siblings;
use crate::{Git, GitError, Worktree};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// Every worktree of the repository, the main one first, as git lists them. `prunable` is the folder gone from
    /// disk, judged on the path git printed; on Windows the answered path has a backslash for each forward slash.
    /// ccvcslib reads git's list as lossy UTF-8 lines, so two paths come back as other paths, reported
    /// prunable unless a folder of the changed name exists: a path that is not UTF-8 has each invalid byte run
    /// replaced by U+FFFD; a path holding a line break (git prints it unquoted) is cut at the first break, and the
    /// rest is a line of its own, ignored unless it reads as one of git's (`worktree <path>`, `HEAD <id>`,
    /// `branch <ref>`, `bare`).
    pub fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        worktrees_from_siblings(GitVcs::default().sibling_working_copies(&self.repo)?, Path::exists)
            .map(|worktrees| worktrees.into_iter().map(|w| Worktree { path: windows_form(w.path), ..w }).collect())
    }
}
