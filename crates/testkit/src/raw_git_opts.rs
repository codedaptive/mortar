//! RawGitOpts is plain data; tests/raw_git.rs covers each field through raw_git.

use std::ffi::OsString;
use std::path::PathBuf;

/// What a raw git run feeds git beyond its arguments.
#[derive(Clone, Debug, Default)]
pub struct RawGitOpts {
    /// Bytes written to git's stdin; `None` gives git a null stdin.
    pub stdin: Option<Vec<u8>>,
    /// Variables set after the scrubbed defaults, so they override them.
    pub env: Vec<(OsString, OsString)>,
    /// Directory git runs in (`-C`) instead of the repository root.
    pub cwd: Option<PathBuf>,
}
