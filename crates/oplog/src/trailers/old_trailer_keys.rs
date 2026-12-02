//! The keys of Wuji's four trailers as spelled before the rename, on commits made then. Read only, never
//! written: every reader takes each as the old spelling of its Wuji- key. Consts only:
//! old_trailer_keys_tests asserts the literal text of each.

/// The old spelling of Wuji-Change-Id.
pub const OLD_CHANGE_ID_KEY: &str = "Mortar-Change-Id";
/// The old spelling of Wuji-Request.
pub const OLD_REQUEST_KEY: &str = "Mortar-Request";
/// The old spelling of Wuji-Zone.
pub const OLD_ZONE_KEY: &str = "Mortar-Zone";
/// The old spelling of Wuji-Squash-Of.
pub const OLD_SQUASH_OF_KEY: &str = "Mortar-Squash-Of";
