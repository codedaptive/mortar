//! hooked_commit_refusal_report: the refusal line, the verb's nothing-moved line, the hook's output line by line,
//! and the hook, code and output fields.

use gitio::HookedCommitRefusal;

use super::hooked_commit_refusal_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn a_hooked_commit_refusal_reports_the_hook_its_code_and_its_output() {
    let rows = [
        (
            "pre-commit exit 7 with two-line output",
            "save",
            HookedCommitRefusal { hook: "pre-commit", code: 7, output: "out one\nerr one\n".to_string() },
            Report {
                verb: "save".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the pre-commit hook refused the commit, exit 7".to_string(),
                    "nothing moved".to_string(),
                    "output: out one".to_string(),
                    "output: err one".to_string(),
                ],
                owner: Some("whoever maintains the pre-commit hook".to_string()),
                next: "fix what the pre-commit hook reports, then ccwuji save again".to_string(),
                fields: vec![
                    ("hook".to_string(), OutValue::Text("pre-commit".to_string())),
                    ("code".to_string(), OutValue::Number(7)),
                    ("output".to_string(), OutValue::Text("out one\nerr one\n".to_string())),
                ],
            },
        ),
        (
            "commit-msg exit 130 with empty output",
            "squash",
            HookedCommitRefusal { hook: "commit-msg", code: 130, output: String::new() },
            Report {
                verb: "squash".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the commit-msg hook refused the commit, exit 130".to_string(),
                    "nothing moved".to_string(),
                ],
                owner: Some("whoever maintains the commit-msg hook".to_string()),
                next: "fix what the commit-msg hook reports, then ccwuji squash again".to_string(),
                fields: vec![
                    ("hook".to_string(), OutValue::Text("commit-msg".to_string())),
                    ("code".to_string(), OutValue::Number(130)),
                    ("output".to_string(), OutValue::Text(String::new())),
                ],
            },
        ),
        (
            "output with no trailing newline",
            "join",
            HookedCommitRefusal { hook: "pre-commit", code: 1, output: "first\nlast".to_string() },
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the pre-commit hook refused the commit, exit 1".to_string(),
                    "nothing moved".to_string(),
                    "output: first".to_string(),
                    "output: last".to_string(),
                ],
                owner: Some("whoever maintains the pre-commit hook".to_string()),
                next: "fix what the pre-commit hook reports, then ccwuji join again".to_string(),
                fields: vec![
                    ("hook".to_string(), OutValue::Text("pre-commit".to_string())),
                    ("code".to_string(), OutValue::Number(1)),
                    ("output".to_string(), OutValue::Text("first\nlast".to_string())),
                ],
            },
        ),
    ];
    for (name, verb, refusal, expected) in rows {
        assert_eq!(hooked_commit_refusal_report(verb, &refusal, "nothing moved"), expected, "{name}");
    }
}
