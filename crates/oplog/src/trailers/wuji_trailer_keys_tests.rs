//! wuji_trailer_keys: each key is its literal Wuji- text.

use super::{WUJI_CHANGE_ID_KEY, WUJI_REQUEST_KEY, WUJI_SQUASH_OF_KEY, WUJI_ZONE_KEY};

#[test]
fn keys_are_their_wuji_text() {
    let rows = [
        (WUJI_CHANGE_ID_KEY, "Wuji-Change-Id"),
        (WUJI_REQUEST_KEY, "Wuji-Request"),
        (WUJI_ZONE_KEY, "Wuji-Zone"),
        (WUJI_SQUASH_OF_KEY, "Wuji-Squash-Of"),
    ];
    for (key, expected) in rows {
        assert_eq!(key, expected);
    }
}
