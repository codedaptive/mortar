use crate::strip_verbatim::strip_verbatim;

#[test]
fn strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes() {
    // (input, the stripped text; None: not a verbatim drive or UNC path, so git_path leaves it unchanged)
    for (input, expected) in [
        (r"\\?\C:\x", Some(r"C:\x")),
        (r"\\?\z:\Users\me\repo", Some(r"z:\Users\me\repo")),
        (r"\\?\D:", Some(r"D:")),
        (r"\\?\UNC\s\sh\x", Some(r"\\s\sh\x")),
        (r"\\?\C:x", None),
        (r"\\?\1:\x", None),
        (r"\\?\Volume{0b1c2d3e-0000-0000-0000-100000000000}\x", None),
        (r"\\.\C:\x", None),
        (r"C:\x", None),
        (r"\\s\sh\x", None),
        ("/tmp/x", None),
    ] {
        assert_eq!(strip_verbatim(input).as_deref(), expected, "{input}");
    }
}
