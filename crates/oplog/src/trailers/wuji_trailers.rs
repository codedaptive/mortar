//! The Wuji trailers of one message. A bare type; pick_wuji_trailers_tests and
//! wuji_trailer_pairs_tests exercise it.

use crate::change_id::ChangeId;

/// Three of Wuji's four trailers on a message; Wuji-Squash-Of is not held here; None means the trailer is
/// absent in both its Wuji- and its old Mortar- spelling.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WujiTrailers {
    /// The Wuji-Change-Id trailer.
    pub change_id: Option<ChangeId>,
    /// The Wuji-Request trailer.
    pub request: Option<String>,
    /// The Wuji-Zone trailer.
    pub zone: Option<String>,
}
