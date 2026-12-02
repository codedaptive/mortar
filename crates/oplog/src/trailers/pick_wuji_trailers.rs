//! Picking Wuji's trailers out of a message's (key, value) trailer pairs, as gitio's trailers returns them.

use super::{
    trailer_value, WujiTrailers, OLD_CHANGE_ID_KEY, OLD_REQUEST_KEY, OLD_ZONE_KEY, WUJI_CHANGE_ID_KEY,
    WUJI_REQUEST_KEY, WUJI_ZONE_KEY,
};
use crate::change_id::{ChangeId, ChangeIdError};

/// Wuji's trailers among `pairs`; a trailer not found in either spelling is None, and other keys are
/// ignored. Each trailer is read in the rule of trailer_value: its last Wuji- pair, else its last pair of
/// the old Mortar- spelling, keys matched ASCII case-insensitively. For the Change-Id, every value of the
/// spelling read is parsed, in order, so a malformed one is refused with Malformed naming its text even
/// when a later one is valid: a corrupted ID is never skipped silently. The other spelling's values are
/// not read, so a malformed Mortar-Change-Id beside a Wuji-Change-Id is ignored. Values are used as given.
pub fn pick_wuji_trailers(pairs: &[(String, String)]) -> Result<WujiTrailers, ChangeIdError> {
    Ok(WujiTrailers {
        change_id: pick_change_id(pairs)?,
        request: trailer_value(pairs, WUJI_REQUEST_KEY, OLD_REQUEST_KEY).map(str::to_string),
        zone: trailer_value(pairs, WUJI_ZONE_KEY, OLD_ZONE_KEY).map(str::to_string),
    })
}

/// The last Change-Id of the spelling trailer_value reads, every value of that spelling parsed in order.
fn pick_change_id(pairs: &[(String, String)]) -> Result<Option<ChangeId>, ChangeIdError> {
    let read_key = if pairs.iter().any(|(key, _)| key.eq_ignore_ascii_case(WUJI_CHANGE_ID_KEY)) {
        WUJI_CHANGE_ID_KEY
    } else {
        OLD_CHANGE_ID_KEY
    };
    let mut change_id = None;
    for (_, value) in pairs.iter().filter(|(key, _)| key.eq_ignore_ascii_case(read_key)) {
        change_id = Some(ChangeId::parse(value)?);
    }
    Ok(change_id)
}
