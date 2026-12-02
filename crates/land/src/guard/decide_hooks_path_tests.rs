//! decide_hooks_path: applies the host's rule. `/abs/hooks` passes and `hooks` is refused on every host; `\abs\hooks`
//! passes on Windows and is refused naming it elsewhere.

use super::decide_hooks_path::decide_hooks_path;
use super::HooksPathError;

/// Each value and what decide_hooks_path must answer on this host: None passes, Some(v) is a Relative refusal naming v.
#[test]
fn applies_the_rule_for_the_host_it_was_built_for() {
    let backslash_refused = if cfg!(windows) { None } else { Some("\\abs\\hooks") };
    let rows: [(&str, Option<&str>); 3] =
        [("/abs/hooks", None), ("hooks", Some("hooks")), ("\\abs\\hooks", backslash_refused)];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|&(value, refused)| {
            let got = match decide_hooks_path(Some(value)) {
                Ok(()) => None,
                Err(HooksPathError::Relative { value }) => Some(value.to_string_lossy().into_owned()),
                Err(other) => return Some(format!("{value:?}: expected {refused:?}, got {other:?}")),
            };
            (got.as_deref() != refused).then(|| format!("{value:?}: expected {refused:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong:\n{}", wrong.join("\n"));
}
