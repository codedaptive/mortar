//! Git::worktree_list: the repository's worktrees. It asks ccvcslib's question 38 (`sibling_working_copies`) in the
//! repository and derives each entry's flags (worktrees_from_siblings), reading git's lock markers from the shared
//! store's admin folders. tests/typed/worktrees.rs covers the reads from disk: a locked worktree, one recorded with a
//! relative path, and one whose folder is gone.

use crate::worktrees_from_siblings::worktrees_from_siblings;
use crate::{Git, GitError, Worktree};
use ccvcslib::{GitVcs, Vcs};
use std::fs;
use std::path::{Path, PathBuf};

impl Git {
    /// Every worktree of the repository, the main one first, as git lists them. `prunable` is the folder gone from
    /// disk; `locked` is git's lock marker present (the main worktree is never locked). ccvcslib reads git's list as
    /// lossy UTF-8 lines, so two paths come back as other paths, reported prunable unless a folder of the changed name
    /// exists, and never matched to their own lock marker: a path that is not UTF-8 has each invalid byte run replaced by U+FFFD; a path
    /// holding a line break (git prints it unquoted) is cut at the first break, and the rest is a line of its own,
    /// ignored unless it reads as one of git's (`worktree <path>`, `HEAD <id>`, `branch <ref>`, `bare`).
    pub fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        let vcs = GitVcs::default();
        worktrees_from_siblings(
            vcs.sibling_working_copies(&self.repo)?,
            Path::exists,
            resolved,
            &locked_roots(&vcs.shared_store(&self.repo)?),
        )
    }
}

/// The root of each linked worktree whose admin folder `<store>/worktrees/<name>` holds git's `locked` file, as
/// `resolved` gives it: the admin folder's `gitdir` file, trailing whitespace trimmed, less its `/.git`, a relative
/// one (worktree.useRelativePaths) joined onto the admin folder. An admin folder that cannot be read counts as not
/// locked, and no `worktrees` folder means no linked worktrees.
fn locked_roots(store: &Path) -> Vec<PathBuf> {
    let Ok(admins) = fs::read_dir(store.join("worktrees")) else {
        return Vec::new();
    };
    admins
        .flatten()
        .map(|entry| entry.path())
        .filter(|admin| admin.join("locked").exists())
        .filter_map(|admin| {
            let gitdir = fs::read_to_string(admin.join("gitdir")).ok()?;
            admin.join(gitdir.trim_end()).parent().map(resolved)
        })
        .collect()
}

/// `path` with symlinks and `..` resolved, so a root git printed and one read from a relative `gitdir` compare equal.
/// A path gone from disk (a prunable root) resolves its longest existing ancestor and keeps the rest as written.
fn resolved(path: &Path) -> PathBuf {
    if let Ok(real) = path.canonicalize() {
        return real;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) if !parent.as_os_str().is_empty() => resolved(parent).join(name),
        _ => path.to_path_buf(),
    }
}
