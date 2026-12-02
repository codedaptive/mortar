//! One `--save-refuse` pattern given to init.

/// `pattern` is non-empty and holds no line break (\n or \r); spaces and a leading `!` (negation) are allowed. Refused otherwise, naming the
/// flag and the pattern.
pub(crate) fn check_save_pattern(pattern: &str) -> Result<(), String> {
    if pattern.is_empty() || pattern.contains(['\n', '\r']) {
        return Err(format!("--save-refuse pattern {pattern:?}: a pattern is non-empty with no line break"));
    }
    Ok(())
}
