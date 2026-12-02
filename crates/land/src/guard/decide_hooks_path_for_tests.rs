//! decide_hooks_path_for: on both hosts unset, absolute, `~`-led and `%(prefix)/`-led values pass and empty and
//! relative values are refused naming the value; on Windows `\`-led, `C:\`, `C:/` and UNC values also pass while
//! drive-relative `C:x` is refused, and on Unix all of those are refused.

use super::decide_hooks_path_for::decide_hooks_path_for;
use super::HooksPathError;

/// Each value, host flag and what decide_hooks_path_for must answer: None passes, Some(v) is a Relative refusal
/// naming v.
#[test]
fn each_value_passes_or_is_refused_as_relative_naming_it_per_host() {
    let rows: [(Option<&str>, bool, Option<&str>); 32] = [
        (None, false, None),
        (Some(""), false, Some("")),
        (Some("/abs/hooks"), false, None),
        (Some("~"), false, None),
        (Some("~/x"), false, None),
        (Some("~user/x"), false, None),
        (Some("%(prefix)/x"), false, None),
        (Some("%(prefix)"), false, Some("%(prefix)")),
        (Some("hooks"), false, Some("hooks")),
        (Some("./hooks"), false, Some("./hooks")),
        (Some("\\abs\\hooks"), false, Some("\\abs\\hooks")),
        (Some("C:x"), false, Some("C:x")),
        (Some("C:\\x"), false, Some("C:\\x")),
        (Some("C:/x"), false, Some("C:/x")),
        (Some("\\\\server\\share\\hooks"), false, Some("\\\\server\\share\\hooks")),
        (Some("\\\\?\\C:\\hooks"), false, Some("\\\\?\\C:\\hooks")),
        (None, true, None),
        (Some(""), true, Some("")),
        (Some("/abs/hooks"), true, None),
        (Some("~"), true, None),
        (Some("~/x"), true, None),
        (Some("~user/x"), true, None),
        (Some("%(prefix)/x"), true, None),
        (Some("%(prefix)"), true, Some("%(prefix)")),
        (Some("hooks"), true, Some("hooks")),
        (Some("./hooks"), true, Some("./hooks")),
        (Some("\\abs\\hooks"), true, None),
        (Some("C:x"), true, Some("C:x")),
        (Some("C:\\x"), true, None),
        (Some("C:/x"), true, None),
        (Some("\\\\server\\share\\hooks"), true, None),
        (Some("\\\\?\\C:\\hooks"), true, None),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|&(value, windows, refused)| {
            let got = match decide_hooks_path_for(value, windows) {
                Ok(()) => None,
                Err(HooksPathError::Relative { value }) => Some(value.to_string_lossy().into_owned()),
                Err(other) => return Some(format!("{value:?} windows={windows}: expected {refused:?}, got {other:?}")),
            };
            (got.as_deref() != refused)
                .then(|| format!("{value:?} windows={windows}: expected {refused:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong:\n{}", wrong.join("\n"));
}
