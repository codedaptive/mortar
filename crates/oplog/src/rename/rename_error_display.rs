//! How a refusal of the rename's move reads: what happened, and what to do next.

use std::fmt;

use super::RenameError;

impl fmt::Display for RenameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenameError::BothFolders { old, new } => write!(
                f,
                "both store folders are there: {} and {}; nothing changed; keep the one in use and move the \
                 other out of the store by hand",
                old.display(),
                new.display()
            ),
            RenameError::FolderNotMoved { old } => write!(
                f,
                "the old store folder {} is not moved yet, so the refs were not moved; nothing changed; run \
                 the folder step first",
                old.display()
            ),
            RenameError::Io { path, source } => write!(
                f,
                "moving {} failed: {source}; fix the cause and run again: each step finishes what is left",
                path.display()
            ),
            RenameError::Lock(e) => write!(f, "the rename lock: {e}"),
            RenameError::Oplog(e) => write!(f, "moving the old refs: {e}"),
        }
    }
}
