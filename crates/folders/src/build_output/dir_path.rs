//! DirFd off macOS: a directory named by its path, with the same methods as dir_fd.rs and no `unsafe`.
//! The looks are by path, and a link (is_link: a symlink, or on Windows any reparse point, a junction among them) is
//! met as Entry::Symlink, never followed. clonefile(2) is macOS only, so a clone here is one of two things. On
//! Windows it is a byte copy: make_dir makes a missing ancestor with create_dir and clone_into copies the tree with
//! copy_tree. On Linux every clone is refused on NO_CLONE before anything is made, and make_dir and clone_into refuse
//! the same way.
//! No unit test: it reads and writes the filesystem; tests/folders/build_output.rs covers it through clone_build_dirs.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{copy_tree, is_link, Entry};

const NOT_MACOS: &str = "clonefile(2) is macOS only; nothing copied";

/// A directory by path; in Entry::File, another non-directory file by path.
pub(crate) struct DirFd(PathBuf);

impl DirFd {
    /// Why every clone is refused here, before anything is made: None on Windows, which copies instead.
    // Windows only: it has no clonefile(2), so its clone is a byte copy; Linux has neither form and refuses.
    pub(crate) const NO_CLONE: Option<&'static str> = if cfg!(windows) { None } else { Some(NOT_MACOS) };

    /// The folder at `path`, taken as it is: it is trusted, and nothing is opened. A path with nothing there is
    /// NotFound, as an open of it is on macOS, so a missing folder is made before a copy into it.
    pub(crate) fn open(path: &Path) -> io::Result<DirFd> {
        fs::metadata(path).map(|_| DirFd(path.to_path_buf()))
    }

    /// What `name` is in this directory, looked at without following a link there.
    pub(crate) fn entry(&self, name: &OsStr) -> Entry {
        let path = self.0.join(name);
        match fs::symlink_metadata(&path) {
            Ok(meta) if is_link(&meta) => Entry::Symlink,
            Ok(meta) if meta.is_dir() => Entry::Dir(DirFd(path)),
            Ok(_) => Entry::File(DirFd(path)),
            Err(e) if e.kind() == ErrorKind::NotFound => Entry::Missing,
            Err(e) => Entry::Unseen(e.to_string()),
        }
    }

    /// Makes the directory `name` here with create_dir, or refuses as NO_CLONE does. One that already exists is not
    /// an error (as mkdirat's EEXIST is not on macOS): the caller looks at `name` next without following a link, and
    /// that decides.
    pub(crate) fn make_dir(&self, name: &OsStr) -> Result<(), String> {
        if let Some(why) = Self::NO_CLONE {
            return Err(why.to_string());
        }
        match fs::create_dir(self.0.join(name)) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => Err(e.to_string()),
            _ => Ok(()),
        }
    }

    /// The same directory again.
    pub(crate) fn try_clone(&self) -> Result<DirFd, String> {
        Ok(DirFd(self.0.clone()))
    }

    /// The same directory again: by path there is no search-only open to make readable.
    pub(crate) fn readable(&self) -> Result<DirFd, String> {
        Ok(DirFd(self.0.clone()))
    }

    /// Copies what this path holds (a directory tree or a file) into the directory `target` as `name` with
    /// copy_tree, or refuses as NO_CLONE does.
    pub(crate) fn clone_into(&self, target: &DirFd, name: &OsStr) -> Result<(), String> {
        if let Some(why) = Self::NO_CLONE {
            return Err(why.to_string());
        }
        copy_tree(&self.0, &target.0.join(name))
    }
}
