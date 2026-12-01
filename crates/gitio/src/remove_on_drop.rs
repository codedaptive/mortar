//! RemoveOnDrop: a temporary index or message file that is removed when it goes out of scope. It only touches the
//! file system, so it has no unit tests; commit_hooks' integration tests that check no temp file is left behind
//! (tests/typed/commit_hooks.rs) cover it.

use std::path::PathBuf;

/// Names a temporary index or message file and removes that file when dropped, by any return path. A failed removal
/// cannot be reported from drop; a file that was never made needs nothing.
pub(crate) struct RemoveOnDrop(pub(crate) PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
