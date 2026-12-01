//! strip_verbatim: the text work behind git_path, on any platform.

/// The text without its verbatim prefix when it is a verbatim drive path (`\\?\` and a drive letter with its colon,
/// then `\` or the end) or a verbatim UNC path (`\\?\UNC\` becomes `\\`); None for any other text.
pub(crate) fn strip_verbatim(text: &str) -> Option<String> {
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        return Some(format!(r"\\{unc}"));
    }
    let rest = text.strip_prefix(r"\\?\")?;
    match rest.as_bytes() {
        [letter, b':', tail @ ..] if letter.is_ascii_alphabetic() && matches!(tail.first(), None | Some(b'\\')) => {
            Some(rest.to_string())
        }
        _ => None,
    }
}
