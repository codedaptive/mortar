//! Copies a build dir by path, byte for byte, where there is no copy-on-write clone (Windows).
//! No unit test: it reads and writes the filesystem; tests/folders/build_output.rs covers it through clone_build_dirs.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;

use super::is_link;

/// Copies `source` (a directory tree, or a file) to `target`, which must not exist yet: its directories and files,
/// with any link inside (is_link) left out and never followed. Nothing already at `target` is overwritten: a target
/// that is there fails the copy before anything is made. A copy that fails after `target` was made removes `target`
/// (and only it) and says "copy failed: <path>: <error>; nothing copied" (or says the removal failed too).
pub(crate) fn copy_tree(source: &Path, target: &Path) -> Result<(), String> {
    let made_dir = match fs::symlink_metadata(source) {
        Ok(meta) if is_link(&meta) => Err(io::Error::other("a link, which is never followed")),
        Ok(meta) if meta.is_dir() => fs::create_dir(target).map(|()| true),
        Ok(_) => OpenOptions::new().write(true).create_new(true).open(target).map(|_| false),
        Err(e) => Err(e),
    }
    .map_err(|e| format!("copy failed: {}: {e}; nothing copied", source.display()))?;
    let copied = if made_dir {
        copy_dir(source, target)
    } else {
        fs::copy(source, target).map(drop).map_err(at(source))
    };
    let Err(why) = copied else {
        return Ok(());
    };
    let removed = if made_dir { fs::remove_dir_all(target) } else { fs::remove_file(target) };
    match removed {
        Ok(()) => Err(format!("copy failed: {why}; nothing copied")),
        Err(e) => Err(format!("copy failed: {why}; removing {} failed: {e}", target.display())),
    }
}

/// Copies what the directory `source` holds into the directory `target`, made empty just before.
fn copy_dir(source: &Path, target: &Path) -> Result<(), String> {
    for entry in fs::read_dir(source).map_err(at(source))? {
        let entry = entry.map_err(at(source))?;
        let from = entry.path();
        let meta = fs::symlink_metadata(&from).map_err(at(&from))?;
        if is_link(&meta) {
            continue;
        }
        let to = target.join(entry.file_name());
        if meta.is_dir() {
            fs::create_dir(&to).map_err(at(&to))?;
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(at(&from))?;
        }
    }
    Ok(())
}

/// An io error as "<path>: <error>".
fn at(path: &Path) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}
