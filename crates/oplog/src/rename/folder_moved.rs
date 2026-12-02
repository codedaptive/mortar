//! What the folder step did.
//! A bare type; no unit test. Covered by the crate's integration tests (tests/oplog/rename_layout.rs).

use std::path::PathBuf;

/// `folder`: the old store folder is now the new one (this run renamed it, or a racing run did).
/// `files`: each old-named file renamed, by its new path. `left_old`: each old-named file left because a
/// new-named one is beside it, by its old path; the verb names them in its report.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderMoved {
    pub folder: bool,
    pub files: Vec<PathBuf>,
    pub left_old: Vec<PathBuf>,
}
