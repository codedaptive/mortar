//! old_change_id_key: the key is its literal Mortar- text.

use super::OLD_CHANGE_ID_KEY;

#[test]
fn key_is_its_old_mortar_text() {
    assert_eq!(OLD_CHANGE_ID_KEY, "Mortar-Change-Id");
}
