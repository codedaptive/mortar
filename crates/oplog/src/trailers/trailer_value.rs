//! The rule "the Wuji- spelling wins, else the old Mortar- one" applied to a trailer's value;
//! pick_wuji_trailers applies the same rule to choose the Change-Id spelling it parses.

/// The value of the last pair in `pairs` whose key is `key`; when there is none, the value of the last pair
/// whose key is `old_key`; None when neither is there. Keys match ASCII case-insensitively, as git matches
/// trailer keys. The last pair wins because Wuji writes its trailers last.
pub fn trailer_value<'a>(pairs: &'a [(String, String)], key: &str, old_key: &str) -> Option<&'a str> {
    let last = |wanted: &str| {
        pairs.iter().rev().find(|(k, _)| k.eq_ignore_ascii_case(wanted)).map(|(_, v)| v.as_str())
    };
    last(key).or_else(|| last(old_key))
}
