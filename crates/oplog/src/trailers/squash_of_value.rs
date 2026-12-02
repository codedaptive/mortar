//! Reads the Squash-Of trailer: Wuji-Squash-Of, else the old Mortar-Squash-Of, by trailer_value's rule.

use super::{trailer_value, OLD_SQUASH_OF_KEY, WUJI_SQUASH_OF_KEY};

/// The value of Wuji-Squash-Of in `pairs` (the zone tip commit id, in hex, a squash was made from), else of the
/// old Mortar-Squash-Of, by trailer_value's rule; None when neither is there. The value is returned as written,
/// not parsed: the caller parses the id.
pub fn squash_of_value(pairs: &[(String, String)]) -> Option<&str> {
    trailer_value(pairs, WUJI_SQUASH_OF_KEY, OLD_SQUASH_OF_KEY)
}
