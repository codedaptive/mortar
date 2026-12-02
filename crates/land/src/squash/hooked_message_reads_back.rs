//! hooked_message_reads_back: whether the message the commit hooks left keeps the trailers and request lines of
//! the squash Wuji composed. hooked_squash_commit parses the Change-Id values oplog's pick reads (every
//! Wuji-Change-Id, or the old Mortar-Change-Id ones only when no Wuji one is there) before calling it and builds
//! its Unreadable from the part it names.
//! hooked_message_reads_back_tests covers it.

use crate::squash::{last_trailer_value, squash_message_requests};

/// Ok when every pair of `written` (the trailers squash_trailer_pairs made, in order) is the last value of its key
/// in `hooked_trailers` (git's trailers of `hooked`), and `hooked`'s request lines read back as `requests`. Each
/// pair is compared by the key it was written under (oplog's WUJI_SQUASH_OF_KEY for the squash-of), so an old
/// spelling in `hooked_trailers` does not stand in for it. Otherwise the part that does not read back: the first
/// written key whose value is missing or differs, else "requests". Trailers the hooks added after Wuji's are allowed;
/// a later value of a written key is the one the readers take, so it must match. Earlier values of a key are not
/// checked here.
pub(crate) fn hooked_message_reads_back(
    written: &[(String, String)],
    hooked_trailers: &[(String, String)],
    requests: &[String],
    hooked: &str,
) -> Result<(), String> {
    if let Some((key, _)) =
        written.iter().find(|(key, value)| last_trailer_value(hooked_trailers, key) != Some(value.as_str()))
    {
        return Err(key.clone());
    }
    match squash_message_requests(hooked) {
        Some(read) if read == requests => Ok(()),
        _ => Err("requests".to_string()),
    }
}
