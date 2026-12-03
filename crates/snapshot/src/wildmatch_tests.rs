use crate::wildmatch::wildmatch;

#[test]
fn wildmatch_reads_patterns_as_gits_wildmatch_with_pathname() {
    let rows: [(&str, &[u8], bool); 38] = [
        // `*` never crosses `/`.
        ("*.pem", b"a.pem", true),
        ("*.pem", b"d/a.pem", false),
        ("d/*", b"d/a", true),
        ("d/*", b"d/a/b", false),
        // `?` is one byte, never `/`.
        ("a?c", b"abc", true),
        ("a?c", b"a/c", false),
        ("a?c", b"ac", false),
        // A leading `**/` matches zero or more folders.
        ("**/.env", b".env", true),
        ("**/.env", b"a/b/.env", true),
        ("**/.env", b"a/.envx", false),
        // A trailing `/**` matches everything inside, not the folder itself.
        ("dir/**", b"dir/x", true),
        ("dir/**", b"dir/x/y", true),
        ("dir/**", b"dir", false),
        // `/**/` matches zero or more folders.
        ("a/**/b", b"a/b", true),
        ("a/**/b", b"a/x/b", true),
        ("a/**/b", b"a/x/y/b", true),
        ("a/**/b", b"a/xb", false),
        // `**` inside a name acts as `*`.
        ("a**b", b"axyb", true),
        ("a**b", b"ab", true),
        ("a**b", b"a/b", false),
        // Bracket expressions, negated with `!` or `^`, never matching `/`.
        ("[ab].txt", b"a.txt", true),
        ("[ab].txt", b"c.txt", false),
        ("[!ab].txt", b"c.txt", true),
        ("[!ab].txt", b"a.txt", false),
        ("[^ab].txt", b"c.txt", true),
        ("a[!x]b", b"a/b", false),
        // Ranges.
        ("k[0-9]", b"k7", true),
        ("k[0-9]", b"kx", false),
        // POSIX classes.
        ("[[:digit:]]x", b"5x", true),
        ("[[:digit:]]x", b"ax", false),
        ("[[:upper:]]", b"Q", true),
        ("[[:upper:]]", b"q", false),
        // `\` escapes the next byte.
        ("\\*", b"*", true),
        ("\\*", b"a", false),
        // Whole-text match, no case folding.
        ("a", b"ab", false),
        ("A.pem", b"a.pem", false),
        // Bytes: a non-UTF-8 name matches.
        ("*.pem", b"\xff\xfe.pem", true),
        ("?.pem", b"\xff.pem", true),
    ];
    for (pattern, text, expected) in rows {
        assert_eq!(wildmatch(pattern.as_bytes(), text), expected, "pattern {pattern:?}, text {text:?}");
    }
}
