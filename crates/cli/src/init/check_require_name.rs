//! One evidence name given to init, checked against SPEC-land 10's name rule.

/// `name` is lowercase letters a-z, digits and '-', 1 to 40 characters; refused otherwise, naming `flag` and the name.
pub(crate) fn check_require_name(flag: &str, name: &str) -> Result<(), String> {
    let allowed = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if (1..=40).contains(&name.len()) && name.bytes().all(allowed) {
        return Ok(());
    }
    Err(format!("{flag} name {name:?}: a name is lowercase letters, digits and -, 1 to 40 characters"))
}
