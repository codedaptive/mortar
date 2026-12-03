use crate::git_path_text::git_path_text;
use std::path::{Path, PathBuf};

/// A name `to_str` cannot convert: a lone 0xFF byte on Unix, a lone surrogate on Windows.
#[cfg(unix)]
fn not_unicode_name() -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(b"a\xffb"))
}

#[cfg(windows)]
fn not_unicode_name() -> PathBuf {
    use std::os::windows::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_wide(&[0x61, 0xD800, 0x62]))
}

#[test]
fn git_path_text_writes_separators_as_slash_and_keeps_the_rest() {
    let rows: Vec<(&str, PathBuf, Option<&str>)> = vec![
        ("a nested path joins with '/'", Path::new("a").join("b"), Some("a/b")),
        ("a trailing separator is kept", PathBuf::from("a/"), Some("a/")),
        ("a '.' part is kept", PathBuf::from("./a"), Some("./a")),
        ("a path not UTF-8 has no text", not_unicode_name(), None),
        #[cfg(windows)]
        ("a backslash is a separator on Windows", PathBuf::from("a\\b"), Some("a/b")),
        #[cfg(unix)]
        ("a backslash is a name character on Unix", PathBuf::from("a\\b"), Some("a\\b")),
    ];
    for (name, path, expected) in rows {
        assert_eq!(git_path_text(&path).as_deref(), expected, "{name}");
    }
}
