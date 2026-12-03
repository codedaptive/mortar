//! Display for EvidenceError's own refusals (BadName, BadDetail), each as literal text naming what was refused and
//! saying nothing was recorded. The Git and Oplog arms embed another error's text and have no case here.

use super::EvidenceError;

#[test]
fn evidence_error_names_what_was_refused() {
    let rows = [
        (
            EvidenceError::BadName { name: "Approval".to_string() },
            "\"Approval\" is not an evidence name (lowercase letters, digits and -, 1 to 40 characters); nothing was recorded",
        ),
        (
            EvidenceError::BadDetail { detail: "a\nb".to_string() },
            "the detail \"a\\nb\" holds a line break, but a detail is one line; nothing was recorded",
        ),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(error, text)| {
            let actual = error.to_string();
            (actual != *text).then(|| format!("{error:?}: expected {text:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
