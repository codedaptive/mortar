//! The folder step's second trigger: the old-named files in the store's git dir and each worktree's git dir.
//! No unit test: it reads directories and links and removes files. decide_file_action_tests covers the decision.
//! Covered by the crate's integration tests: tests/oplog/rename_layout.rs (every file renamed in the store's and a
//! worktree's git dir; a new-named file beside an old one leaves the old one and reports it) and
//! tests/oplog/rename_race.rs (two runs at once).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{decide_file_action, FileAction, FolderMoved, RenameError, OLD_NEW_FILES};

/// Looks at `<common>` first, then each directory under `<common>/worktrees` sorted by name; in each, the
/// OLD_NEW_FILES pairs in order. The answer's `folder` is false: the caller sets it.
pub(crate) fn move_old_files(common: &Path) -> Result<FolderMoved, RenameError> {
    let mut moved = FolderMoved::default();
    for dir in std::iter::once(common.to_path_buf()).chain(worktree_git_dirs(common)?) {
        for (old_name, new_name) in OLD_NEW_FILES {
            move_old_file(dir.join(old_name), dir.join(new_name), &mut moved)?;
        }
    }
    Ok(moved)
}

/// The directories under git's `<common>/worktrees`, sorted; none when it is absent.
fn worktree_git_dirs(common: &Path) -> Result<Vec<PathBuf>, RenameError> {
    let worktrees = common.join("worktrees");
    let io = |source| RenameError::Io { path: worktrees.clone(), source };
    let entries = match fs::read_dir(&worktrees) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io(e)),
    };
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(io)?;
        if entry.file_type().map_err(io)?.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    Ok(dirs)
}

/// Renames `old` to `new` without ever replacing a file: a hard link, which refuses an existing `new`, then the
/// old name removed. A link refused because `new` appeared since the look leaves `old` and reports it; `old`
/// gone since the look means a racing run renamed it.
fn move_old_file(old: PathBuf, new: PathBuf, moved: &mut FolderMoved) -> Result<(), RenameError> {
    // The new name is looked at first, so a racing run's rename between the two looks reads as Nothing.
    let new_there = new.exists();
    match decide_file_action(old.exists(), new_there) {
        FileAction::Nothing => Ok(()),
        FileAction::LeaveOld => {
            moved.left_old.push(old);
            Ok(())
        }
        FileAction::Rename => match fs::hard_link(&old, &new) {
            Ok(()) => {
                fs::remove_file(&old).map_err(|source| RenameError::Io { path: old, source })?;
                moved.files.push(new);
                Ok(())
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                moved.left_old.push(old);
                Ok(())
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(source) => Err(RenameError::Io { path: old, source }),
        },
    }
}
