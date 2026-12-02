use crate::windows_form::windows_form;
use std::path::PathBuf;

#[test]
fn windows_form_backslashes_folder_paths_on_windows_only() {
    // (input, the answer on Windows, the answer on any other platform)
    for (input, on_windows, elsewhere) in [
        ("C:/a/b", r"C:\a\b", "C:/a/b"),
        ("//s/sh/x", r"\\s\sh\x", "//s/sh/x"),
        ("/tmp/x", r"\tmp\x", "/tmp/x"),
        (r"C:\a\b", r"C:\a\b", r"C:\a\b"),
    ] {
        let expected = if cfg!(windows) { on_windows } else { elsewhere };
        assert_eq!(windows_form(PathBuf::from(input)), PathBuf::from(expected), "{input}");
    }
}
