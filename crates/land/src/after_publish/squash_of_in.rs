//! squash_of_in: the zone tip a squash commit names, read from its trailers. squash_of_in_tests covers it.

use crate::squash::squash_of_value;
use oplog::{MORTAR_ZONE_KEY, OLD_ZONE_KEY};

/// The squash-of value (squash_of_value: Wuji-Squash-Of, else its old spelling Mortar-Squash-Of) when `trailers`
/// also hold a zone equal to `zone`, read by oplog's trailer_value: the last Wuji-Zone, else the last of its old
/// spelling Mortar-Zone. None for a commit of another zone, one with no zone in either spelling, or one with neither
/// squash-of spelling. Keys match ASCII case-insensitively, as git matches trailer keys.
pub(crate) fn squash_of_in<'a>(trailers: &'a [(String, String)], zone: &str) -> Option<&'a str> {
    oplog::trailer_value(trailers, MORTAR_ZONE_KEY, OLD_ZONE_KEY).filter(|found| *found == zone)?;
    squash_of_value(trailers)
}
