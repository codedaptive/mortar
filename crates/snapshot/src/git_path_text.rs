//! git_path_text: the text of a repository-relative path as git takes it, with '/' separators on every platform.
//! Its tests are in git_path_text_tests.rs.

use std::path::{Path, MAIN_SEPARATOR};

/// The text of `path` with each OS separator written as '/': on Windows each '\\' becomes '/'; on other platforms the
/// text is unchanged, as a backslash there is an ordinary name character. None when `path` is not UTF-8.
/// Nothing else is normalised: a '.' part and a trailing separator are kept (`./a` stays `./a`, `a/` stays `a/`) so
/// gitio still refuses them. That is why it rewrites the text rather than rebuilding it from Path::components, which
/// drops both.
pub(crate) fn git_path_text(path: &Path) -> Option<String> {
    Some(path.to_str()?.replace(MAIN_SEPARATOR, "/"))
}
