//! Which of Wuji's three save trailers a commit lacks (check 2).

use oplog::{WUJI_CHANGE_ID_KEY, WUJI_ZONE_KEY};

/// oplog keeps the request key to itself, so its text is written here.
const REQUEST_KEY: &str = "Wuji-Request";

/// `trailers` is git's `%(trailers:only,unfold)` of the commit: one `Key: value` line each. Names, in this order,
/// what is wrong: `Wuji-Change-Id` when it is missing or empty, `Wuji-Request: <request>` and
/// `Wuji-Zone: <zone>` when that trailer is missing or holds another value. Keys match ASCII case-insensitively, as
/// git matches them, and the last of a repeated key counts. Empty when all three are there.
pub fn trailers_missing(trailers: &str, request: &str, zone: &str) -> Vec<String> {
    let value = |key: &str| {
        trailers
            .lines()
            .filter_map(|line| line.split_once(':'))
            .filter(|(name, _)| name.trim().eq_ignore_ascii_case(key))
            .map(|(_, value)| value.trim())
            .next_back()
    };
    let mut missing = Vec::new();
    if value(WUJI_CHANGE_ID_KEY).is_none_or(str::is_empty) {
        missing.push(WUJI_CHANGE_ID_KEY.to_string());
    }
    if value(REQUEST_KEY) != Some(request) {
        missing.push(format!("{REQUEST_KEY}: {request}"));
    }
    if value(WUJI_ZONE_KEY) != Some(zone) {
        missing.push(format!("{WUJI_ZONE_KEY}: {zone}"));
    }
    missing
}
