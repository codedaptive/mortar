//! From<SnapshotError>: the error comes back unchanged inside Snapshot.

use crate::{SaveError, SnapshotError};
use std::path::PathBuf;

#[test]
fn a_snapshot_error_becomes_snapshot_with_the_same_error() {
    let error = SaveError::from(SnapshotError::UnbornHead { folder: PathBuf::from("/work/f") });
    let SaveError::Snapshot(SnapshotError::UnbornHead { folder }) = error else {
        panic!("expected Snapshot(UnbornHead), got {error:?}");
    };
    assert_eq!(folder, PathBuf::from("/work/f"));
}
