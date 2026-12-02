//! check_save_pattern: non-empty, no line break, spaces allowed; a refusal names the flag and the pattern.

use super::check_save_pattern;

#[test]
fn check_save_pattern_cases() {
    let rows: Vec<(&str, Result<(), String>)> = vec![
        ("**/.env", Ok(())),
        ("a b", Ok(())),
        ("!**/.env.example", Ok(())),
        ("a\nb", Err("--save-refuse pattern \"a\\nb\": a pattern is non-empty with no line break".to_string())),
        ("a\rb", Err("--save-refuse pattern \"a\\rb\": a pattern is non-empty with no line break".to_string())),
        ("", Err("--save-refuse pattern \"\": a pattern is non-empty with no line break".to_string())),
    ];
    for (pattern, expected) in rows {
        assert_eq!(check_save_pattern(pattern), expected, "{pattern:?}");
    }
}
