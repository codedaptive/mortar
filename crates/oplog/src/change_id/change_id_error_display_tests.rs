//! Refusal texts: Malformed names the text and the reason; Random names the system's random source and the cause.

use std::io::ErrorKind;

use super::ChangeIdError;

#[test]
fn malformed_names_text_and_reason() {
    let err = ChangeIdError::Malformed {
        text: "abc".to_string(),
        reason: "it has 3 chars".to_string(),
    };
    assert_eq!(err.to_string(), "not a change ID: \"abc\": it has 3 chars");
}

#[test]
fn random_names_the_random_source_and_the_cause() {
    let err = ChangeIdError::Random {
        source: std::io::Error::new(ErrorKind::NotFound, "no such device here"),
    };
    let text = err.to_string();
    assert!(text.contains("system's random source"), "{text}");
    assert!(!text.contains("/dev/urandom"), "{text}");
    assert!(text.contains("no such device here"), "{text}");
}
