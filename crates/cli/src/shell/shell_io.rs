//! The three calls run_in makes outside itself, given as functions so its unit tests can fake them.

use std::path::{Path, PathBuf};

use gitio::{GitError, Version};

use crate::context::{ContextError, FolderContext};
use crate::report::Report;

/// What the rename's move answers: the old files it left beside new ones, or the report that stops the verb.
type Moved = Result<Vec<PathBuf>, Report>;

/// `read_version` answers the git floor check; in production it is `|| Git::new(cwd).version()`, which runs
/// `git version` and applies gitio's floor. `move_old_state` runs the rename's move for a verb that reads the store,
/// given the verb's name and cwd; in production it is shell::move_old_state. `read_folder` reads an agent verb's
/// folder; in production it is context::read_folder_context.
pub(crate) struct ShellIo<'a> {
    pub read_version: &'a dyn Fn() -> Result<Version, GitError>,
    pub move_old_state: &'a dyn Fn(&str, &Path) -> Moved,
    pub read_folder: &'a dyn Fn(&Path) -> Result<FolderContext, ContextError>,
}
