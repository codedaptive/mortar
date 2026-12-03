use crate::refusing_pattern::refusing_pattern;
use std::path::Path;

/// The head of the default save_refuse list.
const DEFAULT_HEAD: [&str; 5] = ["**/.env", "**/.env.*", "!**/.env.example", "!**/.env.sample", "**/*.pem"];

#[test]
fn refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated() {
    let rows: [(&[&str], &str, Option<&str>); 10] = [
        (&DEFAULT_HEAD, ".env", Some("**/.env")),
        (&DEFAULT_HEAD, "src/.env.local", Some("**/.env.*")),
        (&DEFAULT_HEAD, "src/.env.example", None),
        (&DEFAULT_HEAD, ".env.sample", None),
        (&DEFAULT_HEAD, "k.pem", Some("**/*.pem")),
        (&DEFAULT_HEAD, "README.md", None),
        (&["**/.env.*", "!**/.env.example", "a/**"], "a/.env.example", Some("a/**")),
        (&["a/**", "!**/.env.example"], "a/.env.example", None),
        (&["\\!x"], "!x", Some("\\!x")),
        (&["\\!x"], "x", None),
    ];
    for (patterns, path, expected) in rows {
        let refuse: Vec<String> = patterns.iter().map(|p| p.to_string()).collect();
        assert_eq!(refusing_pattern(&refuse, Path::new(path)), expected, "patterns {patterns:?}, path {path:?}");
    }
}
