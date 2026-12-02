//! The keys of Wuji's four trailers, all four written and read in oplog (Squash-Of through
//! squash_of_value and squash_of_pair). Consts only:
//! wuji_trailer_keys_tests asserts the literal text of each.

/// The trailer carrying the permanent change ID.
pub const WUJI_CHANGE_ID_KEY: &str = "Wuji-Change-Id";
/// The trailer naming the request a commit belongs to.
pub(crate) const WUJI_REQUEST_KEY: &str = "Wuji-Request";
/// The trailer naming the zone a commit belongs to.
pub const WUJI_ZONE_KEY: &str = "Wuji-Zone";
/// The trailer naming the zone tip a squash was made from.
pub const WUJI_SQUASH_OF_KEY: &str = "Wuji-Squash-Of";
