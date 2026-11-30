//! saved_state: whether a folder's files equal the target's last snapshot, with the folder's tree (built without a
//! formatter) and the files the size cap refused, with the caller's excludes as git pathspecs.
//! No unit test: it only calls saved_state_of with Excludes::Pathspecs; saved_state_of's header lists the
//! integration cases, which run through saved_state.

use crate::excludes::Excludes;
use crate::saved_state_of::saved_state_of;
use crate::{SavedState, SnapshotError, SnapshotTarget};
use gitio::Git;
use std::path::Path;

/// Whether `folder`'s tree, built as snapshot builds it, equals the tree of the target's snapshot ref
/// (snapshot_ref_name, as snapshot), and each new file the size cap left out of that tree. `saved` is false when
/// the trees differ or there is no snapshot yet; `refused` is reported whether or not the folder is saved. `_git`
/// is not used: every run uses git from PATH in `folder`, which must be the folder's top. The caller passes
/// the excludes (git pathspecs, passed as given) and the size cap it snapshots with; any other pair can make the
/// trees differ. It returns the tree it built as `tree`,
/// built without a formatter (snapshot_formatted runs one first, so with a formatter its tree can differ).
/// Writes tree objects (folder_tree does, through gitio's snapshot_tree) but moves no ref and appends no op record.
/// Its readers are the callers that must know whether a folder's work is kept (the cli's commands); folders' remove
/// takes `saved` and the refused paths from its caller and refuses unless `saved` is true and no file was refused.
/// That rule is not applied here.
pub fn saved_state(
    _git: &Git,
    folder: &Path,
    target: &SnapshotTarget,
    extra_excludes: &[String],
    size_cap: u64,
) -> Result<SavedState, SnapshotError> {
    saved_state_of(folder, target, Excludes::Pathspecs(extra_excludes), size_cap)
}
