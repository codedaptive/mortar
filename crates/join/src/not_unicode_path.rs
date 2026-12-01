//! not_unicode_path: a path whose text is `before`, one unit that is not Unicode, then `after`. Test support for the
//! refusal of a path that is not UTF-8, built the way each platform's paths can hold such a unit.

use std::path::PathBuf;

// Unix paths are bytes: 0xFF is not UTF-8.
#[cfg(unix)]
pub(crate) fn not_unicode_path(before: &str, after: &str) -> PathBuf {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(OsString::from_vec([before.as_bytes(), &[0xFF], after.as_bytes()].concat()))
}

// Windows paths are UTF-16: a lone surrogate is not Unicode.
#[cfg(windows)]
pub(crate) fn not_unicode_path(before: &str, after: &str) -> PathBuf {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let wide: Vec<u16> = before.encode_utf16().chain([0xD800]).chain(after.encode_utf16()).collect();
    PathBuf::from(OsString::from_wide(&wide))
}
