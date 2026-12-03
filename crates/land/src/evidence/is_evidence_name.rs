//! is_evidence_name: the evidence name rule. is_evidence_name_tests covers it.

/// The longest evidence name, in characters.
const MAX_LEN: usize = 40;

/// True when `name` is 1 to 40 characters, each a lowercase ASCII letter, a digit or `-`.
pub fn is_evidence_name(name: &str) -> bool {
    (1..=MAX_LEN).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
