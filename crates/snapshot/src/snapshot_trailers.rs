//! snapshot_trailers: the trailers a snapshot commit carries, built by oplog's wuji_trailer_pairs.

use oplog::{wuji_trailer_pairs, WujiTrailers};

use crate::SnapshotTarget;

/// The Wuji-Request then Wuji-Zone pairs for `target`, in that order; a snapshot commit carries no
/// Wuji-Change-Id, so change_id is None and wuji_trailer_pairs skips it.
pub(crate) fn snapshot_trailers(target: &SnapshotTarget) -> Vec<(String, String)> {
    wuji_trailer_pairs(&WujiTrailers {
        change_id: None,
        request: Some(target.request.clone()),
        zone: Some(target.zone.clone()),
    })
}
