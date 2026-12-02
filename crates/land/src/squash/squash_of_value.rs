//! squash_of_value: the zone tip a squash commit's trailers name. squash_of_value_tests covers it.

use crate::squash::WUJI_SQUASH_OF_KEY;

/// The squash-of spelling written before the rename. Read, never written: SPEC-oplog's rule for old trailer
/// spellings, applied to land's own trailer. oplog exports no constant for it.
const OLD_SQUASH_OF_KEY: &str = "Mortar-Squash-Of";

/// The squash-of value by oplog's trailer_value: the last Wuji-Squash-Of value in `trailers`, else the last value
/// of its old spelling, Mortar-Squash-Of; None when neither is there. A message carrying both spellings is read by
/// its Wuji- one. Keys match ASCII case-insensitively, as git matches trailer keys.
pub(crate) fn squash_of_value(trailers: &[(String, String)]) -> Option<&str> {
    oplog::trailer_value(trailers, WUJI_SQUASH_OF_KEY, OLD_SQUASH_OF_KEY)
}
