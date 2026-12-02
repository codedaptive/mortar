//! Every way the rename's move can be refused.
//! A bare type; rename_error_display_tests exercises each variant's text, rename_error_source_tests its source.

use std::path::PathBuf;

use crate::locks::LockError;
use crate::store::OplogError;

/// A refusal of the folder step or the refs step. Debug only: io::Error is neither Clone nor Eq.
#[derive(Debug)]
pub enum RenameError {
    /// The old store folder and the new one are both there; nothing changed.
    BothFolders { old: PathBuf, new: PathBuf },
    /// The refs step found the old store folder not yet moved; nothing changed.
    FolderNotMoved { old: PathBuf },
    /// A file system call on `path` failed.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// Taking or releasing the `rename` lock failed.
    Lock(LockError),
    /// Listing the old refs or applying the refs' move failed.
    Oplog(OplogError),
}
