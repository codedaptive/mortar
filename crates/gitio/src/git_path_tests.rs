use crate::git_path;
use std::path::Path;

/// On Windows the verbatim prefixes go and a path that is not valid UTF-8 stays; elsewhere every path stays.
#[test]
fn git_path_strips_verbatim_prefixes_on_windows_only() {
    #[cfg(not(windows))]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        assert_eq!(git_path(Path::new(r"\\?\C:\x")), Path::new(r"\\?\C:\x"));
        assert_eq!(git_path(Path::new("/tmp/x")), Path::new("/tmp/x"));
        let not_utf8 = Path::new(OsStr::from_bytes(b"/tmp/\xff"));
        assert_eq!(git_path(not_utf8), not_utf8);
    }
    #[cfg(windows)]
    {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
        assert_eq!(git_path(Path::new(r"\\?\C:\x")), Path::new(r"C:\x"));
        assert_eq!(git_path(Path::new(r"\\?\UNC\s\sh\x")), Path::new(r"\\s\sh\x"));
        assert_eq!(git_path(Path::new(r"C:\x")), Path::new(r"C:\x"));
        // `\\?\C:\` then an unpaired surrogate: not valid UTF-8, so unchanged.
        let not_utf8 = PathBuf::from(OsString::from_wide(&[92, 92, 63, 92, 67, 58, 92, 0xD800]));
        assert_eq!(git_path(&not_utf8), not_utf8);
    }
}
