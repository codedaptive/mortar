//! What stands at a recorded item's path when uninstall looks.
//! A bare type; plan_uninstall_tests exercises it.

/// Gone: nothing there. File: a regular file, with content_hash of its bytes. Dir: a folder. Other: anything else
/// (a symlink included), or a path that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemState {
    Gone,
    File { hash: String },
    Dir,
    Other,
}
