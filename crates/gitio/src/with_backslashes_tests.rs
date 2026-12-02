use crate::with_backslashes::with_backslashes;

#[test]
fn with_backslashes_turns_each_forward_slash_into_a_backslash() {
    // (input, the text with a backslash for each forward slash)
    for (input, expected) in [
        ("C:/a/b", r"C:\a\b"),
        ("//server/share/x", r"\\server\share\x"),
        (r"C:\a\b", r"C:\a\b"),
        (r"C:\a/b", r"C:\a\b"),
        ("C:/a/", r"C:\a\"),
        ("name", "name"),
        ("", ""),
        ("C:/é/ü", r"C:\é\ü"),
    ] {
        assert_eq!(with_backslashes(input), expected, "{input}");
    }
}
