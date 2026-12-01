//! CommitFilesStart: what read_commit_files_start reads for commit_files_with_commit_hooks before it commits. A plain
//! struct with no behaviour, so it has no unit test; the commit_files_zit tests (tests/commit_files_zit/committing.rs,
//! kills.rs and commit_hooks.rs) cover it through commit_files_with_commit_hooks.

use crate::landing::LandingState;
use gitio::Oid;
use std::path::PathBuf;

/// `integration_ref` is integration's full ref, `tip` the commit it stands at, `common` the repository's common dir
/// (where the landing state lives) and `resolved` the landing state decide_commit_files accepted, whose newest
/// member's integration is `tip`.
pub(crate) struct CommitFilesStart {
    pub(crate) integration_ref: String,
    pub(crate) tip: Oid,
    pub(crate) common: PathBuf,
    pub(crate) resolved: LandingState,
}
