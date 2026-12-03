//! One step's throwaway repositories. Data only: World::new (world_new.rs) makes them and the shell step
//! (steps/shell.rs) checks what it made on every drive.

use std::ffi::OsString;
use std::path::PathBuf;

use super::Scratch;

/// Under `root`: `work`, the working repository (main and integration at `base`, remote `origin`); `origin.git`, the
/// bare remote holding `main`; `other`, a second clone of the remote, for "someone else". All are removed with the
/// scratch folder. `path` is every child's PATH: cargo's own build output folder, holding the `ccwuji` it built, which
/// the guard hooks run too, then the drive's own PATH (world_bin_path). `tmp` is every
/// child's TMPDIR, TMP and TEMP, a throwaway folder of its own outside `root`: what a child leaves there (ccvcslib's
/// `ccvcslib-git-slots-<uid>/`) never shows in the repositories; World::close removes it with the scratch folder.
pub struct World {
    pub root: PathBuf,
    pub work: PathBuf,
    pub origin: PathBuf,
    pub other: PathBuf,
    pub base: String,
    pub path: OsString,
    pub tmp: Scratch,
    pub(super) scratch: Scratch,
}
