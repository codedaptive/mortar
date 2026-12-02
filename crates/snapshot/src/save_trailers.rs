//! save_trailers: the trailers a save commit carries, built by oplog's wuji_trailer_pairs.

use crate::SnapshotTarget;
use oplog::{wuji_trailer_pairs, ChangeId, WujiTrailers};

/// The Wuji-Change-Id, Wuji-Request and Wuji-Zone pairs for `change_id` and `target`, in that order.
pub(crate) fn save_trailers(change_id: &ChangeId, target: &SnapshotTarget) -> Vec<(String, String)> {
    wuji_trailer_pairs(&WujiTrailers {
        change_id: Some(change_id.clone()),
        request: Some(target.request.clone()),
        zone: Some(target.zone.clone()),
    })
}
