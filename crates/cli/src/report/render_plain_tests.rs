//! render_plain: the lines, then owner when there is one, and always `next: ...` last; with savings, their line
//! and an empty line first.

use super::{render_plain, ExitCode, OutValue, Report};
use crate::savings::Savings;

fn report(lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "init".to_string(),
        exit: ExitCode::Done,
        outcome: "written".to_string(),
        lines: lines.iter().map(|l| l.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: vec![("config_path".to_string(), OutValue::Text("/r/.git/wuji/config.json".to_string()))],
    }
}

#[test]
fn lines_then_next_and_no_fields() {
    assert_eq!(
        render_plain(&report(&["wrote /c.json", "zones: a"], None, "ccwuji folder zone a p")),
        "wrote /c.json\nzones: a\nnext: ccwuji folder zone a p\n"
    );
}

#[test]
fn a_refusal_shows_its_owner_before_next() {
    let mut refused = report(&["config differs in: remote"], Some("the existing config at /c.json"), "ccwuji init");
    refused.exit = ExitCode::Refused;
    refused.outcome = "refused".to_string();
    assert_eq!(
        render_plain(&refused),
        "config differs in: remote\nowner: the existing config at /c.json\nnext: ccwuji init\n"
    );
}

#[test]
fn no_lines_is_only_the_next_line() {
    assert_eq!(render_plain(&report(&[], None, "repeat the same command")), "next: repeat the same command\n");
}

#[test]
fn the_last_line_is_always_next() {
    for owner in [None, Some("pid 7 on h")] {
        let text = render_plain(&report(&["a", "b"], owner, "do it"));
        assert_eq!(text.lines().last(), Some("next: do it"));
    }
}

fn with_saved(mut report: Report) -> Report {
    let savings = Savings { baseline: "git status --short over this folder".to_string(), baseline_chars: 400 };
    report.fields.push(("savings".to_string(), OutValue::Saved(savings)));
    report
}

#[test]
fn savings_open_with_their_line_then_the_unchanged_body() {
    // Body "a\nnext: do it\n" is 2 + 12 = 14 chars: X = 4; 400 chars: B = 100; N = 96, 96%.
    assert_eq!(
        render_plain(&with_saved(report(&["a"], None, "do it"))),
        "[ccwuji] tokens saved ≈ 96 (96%), estimate\n\na\nnext: do it\n"
    );
}

#[test]
fn the_output_is_counted_in_characters_not_bytes() {
    // Body "ééééé\nnext: do it\n" is 6 + 12 = 18 chars (23 bytes): X = 5 (bytes would give 6); 400 chars: B = 100;
    // N = 95, 95% (bytes would give 94, 94%).
    let text = render_plain(&with_saved(report(&["ééééé"], None, "do it")));
    assert!(text.starts_with("[ccwuji] tokens saved ≈ 95 (95%), estimate\n"), "{text}");
    assert!(text.ends_with("\n\nééééé\nnext: do it\n"), "{text}");
}
