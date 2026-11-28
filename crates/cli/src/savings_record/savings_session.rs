//! The session a savings.jsonl line carries.

use std::ffi::OsStr;

/// The CODETEAM_SESSION value, kept pure so it is tested without setting the process's environment: None when
/// unset (None) or empty, so no log line is written; else the value through to_string_lossy.
pub fn savings_session(value: Option<&OsStr>) -> Option<String> {
    value.filter(|value| !value.is_empty()).map(|value| value.to_string_lossy().into_owned())
}
