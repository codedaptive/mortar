//! Squash-Of writes the Wuji key and its value can be read back unchanged.

use super::{squash_of_pair, squash_of_value};

#[test]
fn writes_wuji_spelling_and_round_trips() {
    for value in [
        "0123456789abcdef0123456789abcdef01234567",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    ] {
        let pair = squash_of_pair(value);
        assert_eq!(pair, ("Wuji-Squash-Of".to_string(), value.to_string()), "{value}");
        assert_eq!(squash_of_value(&[pair]), Some(value), "{value}");
    }
}
