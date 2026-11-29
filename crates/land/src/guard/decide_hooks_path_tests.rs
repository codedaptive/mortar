//! decide_hooks_path: unset, absolute, `~`-led and `%(prefix)/`-led values pass; empty and relative values, and
//! `%(prefix)` without its slash (git expands only `%(prefix)/`), are refused naming the value.

use super::decide_hooks_path::decide_hooks_path;
use super::HooksPathError;

/// Each value and what decide_hooks_path must answer: None passes, Some(v) is a Relative refusal naming v.
#[test]
fn each_value_passes_or_is_refused_as_relative_naming_it() {
    let rows: [(Option<&str>, Option<&str>); 10] = [
        (None, None),
        (Some(""), Some("")),
        (Some("/abs/hooks"), None),
        (Some("~"), None),
        (Some("~/x"), None),
        (Some("~user/x"), None),
        (Some("%(prefix)/x"), None),
        (Some("%(prefix)"), Some("%(prefix)")),
        (Some("hooks"), Some("hooks")),
        (Some("./hooks"), Some("./hooks")),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|&(value, refused)| {
            let got = match decide_hooks_path(value) {
                Ok(()) => None,
                Err(HooksPathError::Relative { value }) => Some(value.to_string_lossy().into_owned()),
                Err(other) => return Some(format!("{value:?}: expected {refused:?}, got {other:?}")),
            };
            (got.as_deref() != refused).then(|| format!("{value:?}: expected {refused:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong:\n{}", wrong.join("\n"));
}
