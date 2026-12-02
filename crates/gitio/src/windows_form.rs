//! windows_form: a folder path git gave, in Windows' form. windows_form_tests covers it on every platform.

use crate::with_backslashes::with_backslashes;
use std::path::PathBuf;

/// On Windows a path whose text is UTF-8 comes back with a backslash for each forward slash (with_backslashes), as
/// Windows writes folder paths. On Windows a path that is not valid UTF-8, and every path on other platforms, comes
/// back as given.
pub(crate) fn windows_form(path: PathBuf) -> PathBuf {
    match path.to_str().filter(|_| cfg!(windows)).map(with_backslashes) {
        Some(text) => PathBuf::from(text),
        None => path,
    }
}
