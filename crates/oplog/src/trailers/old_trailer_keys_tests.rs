//! old_trailer_keys: each key is its literal Mortar- text, the spelling before the rename.

use super::{OLD_CHANGE_ID_KEY, OLD_REQUEST_KEY, OLD_SQUASH_OF_KEY, OLD_ZONE_KEY};

#[test]
fn keys_are_their_old_mortar_text() {
    let rows = [
        (OLD_CHANGE_ID_KEY, "Mortar-Change-Id"),
        (OLD_REQUEST_KEY, "Mortar-Request"),
        (OLD_ZONE_KEY, "Mortar-Zone"),
        (OLD_SQUASH_OF_KEY, "Mortar-Squash-Of"),
    ];
    for (key, expected) in rows {
        assert_eq!(key, expected);
    }
}
