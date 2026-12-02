//! old_request_key: the key is its literal Mortar- text.

use super::OLD_REQUEST_KEY;

#[test]
fn key_is_its_old_mortar_text() {
    assert_eq!(OLD_REQUEST_KEY, "Mortar-Request");
}
