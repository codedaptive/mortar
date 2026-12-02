//! Writes the Squash-Of trailer, always in the Wuji- spelling.

use super::WUJI_SQUASH_OF_KEY;

/// The (Wuji-Squash-Of, `value`) pair gitio's with_trailers writes; `value` is the zone tip commit id, in hex,
/// a squash was made from. The old Mortar- spelling is never written.
pub fn squash_of_pair(value: &str) -> (String, String) {
    (WUJI_SQUASH_OF_KEY.to_string(), value.to_string())
}
