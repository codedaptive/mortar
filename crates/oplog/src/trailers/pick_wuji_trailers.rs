//! Picking Wuji's trailers out of a message's (key, value) trailer pairs, as gitio's trailers returns them.

use super::{
    trailer_value, WujiTrailers, OLD_CHANGE_ID_KEY, OLD_REQUEST_KEY, OLD_ZONE_KEY, WUJI_CHANGE_ID_KEY,
    WUJI_REQUEST_KEY, WUJI_ZONE_KEY,
};
use crate::change_id::{ChangeId, ChangeIdError};

/// Wuji's trailers among `pairs`; a trailer not found in either spelling is None, and other keys are
/// ignored. Each trailer is read by trailer_value: its last Wuji- pair, else its last pair of the old
/// Mortar- spelling, keys matched ASCII case-insensitively. Every Change-Id value of either spelling is
/// parsed, in order, so a malformed one is refused with Malformed naming its text even when another is
/// valid: a corrupted ID is never skipped silently. Values are used as given.
pub fn pick_wuji_trailers(pairs: &[(String, String)]) -> Result<WujiTrailers, ChangeIdError> {
    let is_change_id =
        |key: &str| key.eq_ignore_ascii_case(WUJI_CHANGE_ID_KEY) || key.eq_ignore_ascii_case(OLD_CHANGE_ID_KEY);
    for (_, value) in pairs.iter().filter(|(key, _)| is_change_id(key)) {
        ChangeId::parse(value)?;
    }
    Ok(WujiTrailers {
        change_id: trailer_value(pairs, WUJI_CHANGE_ID_KEY, OLD_CHANGE_ID_KEY).map(ChangeId::parse).transpose()?,
        request: trailer_value(pairs, WUJI_REQUEST_KEY, OLD_REQUEST_KEY).map(str::to_string),
        zone: trailer_value(pairs, WUJI_ZONE_KEY, OLD_ZONE_KEY).map(str::to_string),
    })
}
