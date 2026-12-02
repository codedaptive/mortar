//! with_backslashes: the text work behind windows_form, on any platform. with_backslashes_tests covers it.

/// The text with each `/` replaced by `\`; every other character kept.
pub(crate) fn with_backslashes(text: &str) -> String {
    text.replace('/', r"\")
}
