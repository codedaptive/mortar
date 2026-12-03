//! Makes the Squash-Of trailer's pair, always in the Wuji- spelling; the caller writes it.

use super::WUJI_SQUASH_OF_KEY;

/// The (Wuji-Squash-Of, `value`) pair the caller writes through gitio's with_trailers; `value` is the zone
/// tip commit id, in hex, a squash was made from. The old Mortar- spelling is never written.
pub fn squash_of_pair(value: &str) -> (String, String) {
    (WUJI_SQUASH_OF_KEY.to_string(), value.to_string())
}
