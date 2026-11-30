//! Git: one repository, and the git binary and extra environment gitio's own runs use.

use std::ffi::OsString;
use std::path::PathBuf;

/// One repository's git. Every question is asked of `repo`. `program` and `env` reach only gitio's own runs (Git::run
/// and the ops built on it: commit_hooks' bare check and temporary-index runs, snapshot_tree, tree_with_paths_typed
/// and tree_with_paths), and `env` the hooks commit_hooks starts too; the ops answered through ccvcslib run the git
/// ccvcslib finds on PATH, with ccvcslib's environment, and read neither.
#[derive(Clone, Debug)]
pub struct Git {
    /// The git binary for gitio's own runs; a bare name is looked up on PATH when the process starts.
    pub program: PathBuf,
    /// The repository directory, passed to git as `-C` on gitio's own runs and as the folder on ccvcslib's.
    pub repo: PathBuf,
    /// Extra environment for gitio's own runs and commit hooks; git_command and hook_command say where it falls
    /// among gitio's own settings.
    pub env: Vec<(OsString, OsString)>,
}
