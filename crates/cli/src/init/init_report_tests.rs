//! init_report: written, replaced and already-done are exit 0 with the folder step as next; refused is exit 3
//! naming the keys and owned by the existing config; every arm carries config_path. Without an evidence rule the
//! three done arms add the no-rule line and name the --require flags as next; refused is the same either way.

use std::path::Path;

use super::{init_report, InitDecision};
use crate::report::{ExitCode, OutValue, Report};

const PATH: &str = "/r/.git/wuji/config.json";

fn path_field() -> Vec<(String, OutValue)> {
    vec![("config_path".to_string(), OutValue::Text(PATH.to_string()))]
}

#[test]
fn write_is_written() {
    assert_eq!(
        init_report(&InitDecision::Write, Path::new(PATH), true),
        Report {
            verb: "init".to_string(),
            exit: ExitCode::Done,
            outcome: "written".to_string(),
            lines: vec!["wrote the Wuji config /r/.git/wuji/config.json".to_string()],
            owner: None,
            next: "ccwuji folder zone <zone> <path>".to_string(),
            fields: path_field(),
        }
    );
}

#[test]
fn replace_is_replaced_naming_the_keys() {
    let decision = InitDecision::Replace { keys: vec!["remote".to_string(), "zones".to_string()] };
    let report = init_report(&decision, Path::new(PATH), true);
    assert_eq!(report.exit as i32, 0);
    assert_eq!(report.outcome, "replaced");
    assert_eq!(report.lines, vec!["replaced the Wuji config /r/.git/wuji/config.json; changed: remote, zones".to_string()]);
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "ccwuji folder zone <zone> <path>");
    assert_eq!(report.fields, path_field());
}

#[test]
fn already_done_changes_nothing() {
    let report = init_report(&InitDecision::AlreadyDone, Path::new(PATH), true);
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "already-done");
    assert_eq!(
        report.lines,
        vec![
            "nothing changed".to_string(),
            "the Wuji config /r/.git/wuji/config.json already holds these values".to_string(),
        ]
    );
    assert_eq!(report.next, "ccwuji folder zone <zone> <path>");
    assert_eq!(report.fields, path_field());
}

#[test]
fn refused_names_the_keys_and_the_owner() {
    let decision = InitDecision::Refused { keys: vec!["origin_branch".to_string(), "cap_bytes".to_string()] };
    for rule_set in [true, false] {
        assert_eq!(
            init_report(&decision, Path::new(PATH), rule_set),
            Report {
                verb: "init".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the Wuji config /r/.git/wuji/config.json holds other values for: origin_branch, cap_bytes"
                        .to_string(),
                    "nothing changed".to_string(),
                ],
                owner: Some("the existing config at /r/.git/wuji/config.json".to_string()),
                next: "ccwuji init with the same values, or add --replace".to_string(),
                fields: path_field(),
            },
            "rule_set {rule_set}"
        );
    }
}

#[test]
fn no_evidence_rule_adds_its_line_and_names_the_require_flags() {
    const NO_RULE: &str = "no evidence rule is set: land and publish refuse until one is";
    let rows = [
        (InitDecision::Write, "written", vec!["wrote the Wuji config /r/.git/wuji/config.json", NO_RULE]),
        (
            InitDecision::Replace { keys: vec!["evidence".to_string()] },
            "replaced",
            vec!["replaced the Wuji config /r/.git/wuji/config.json; changed: evidence", NO_RULE],
        ),
        (
            InitDecision::AlreadyDone,
            "already-done",
            vec!["nothing changed", "the Wuji config /r/.git/wuji/config.json already holds these values", NO_RULE],
        ),
    ];
    for (decision, outcome, lines) in rows {
        assert_eq!(
            init_report(&decision, Path::new(PATH), false),
            Report {
                verb: "init".to_string(),
                exit: ExitCode::Done,
                outcome: outcome.to_string(),
                lines: lines.iter().map(|l| l.to_string()).collect(),
                owner: None,
                next: "ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none"
                    .to_string(),
                fields: path_field(),
            },
            "{outcome}"
        );
    }
}
