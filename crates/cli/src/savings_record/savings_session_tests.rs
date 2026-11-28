//! savings_session: set, unset and empty session values.

use std::ffi::OsStr;

use super::savings_session;

#[test]
fn session_value() {
    for (value, expected) in [
        (Some(OsStr::new("harness")), Some("harness")),
        (None, None),
        (Some(OsStr::new("")), None),
    ] {
        assert_eq!(savings_session(value), expected.map(str::to_owned), "session {value:?}");
    }
}
