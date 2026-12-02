//! Wuji's trailers as the (key, value) pairs gitio's with_trailers writes; always the Wuji- spelling.

use super::{WujiTrailers, WUJI_CHANGE_ID_KEY, WUJI_REQUEST_KEY, WUJI_ZONE_KEY};

/// The present trailers as pairs, in the order Wuji-Change-Id, Wuji-Request, Wuji-Zone; an absent one is
/// skipped.
pub fn wuji_trailer_pairs(trailers: &WujiTrailers) -> Vec<(String, String)> {
    [
        (WUJI_CHANGE_ID_KEY, trailers.change_id.as_ref().map(|id| id.as_str().to_string())),
        (WUJI_REQUEST_KEY, trailers.request.clone()),
        (WUJI_ZONE_KEY, trailers.zone.clone()),
    ]
    .into_iter()
    .filter_map(|(key, value)| value.map(|value| (key.to_string(), value)))
    .collect()
}
