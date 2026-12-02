//! hooked_squash_error_report: each HookedCommitSquashError arm's report.

use gitio::{HookedCommitRefusal, Oid};
use land::{HookedCommitSquashError, SquashError};
use oplog::WUJI_ZONE_KEY;

use super::{hooked_squash_error_report, squash_error_report};
use crate::report::{ExitCode, OutValue, Report};

const A: &str = "1111111111111111111111111111111111111111";

fn refused(lines: &[&str], owner: &str, next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "squash".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn each_hooked_squash_error_has_its_report() {
    let squash = || SquashError::AttrSourceMissing { commit: Oid::parse(A).unwrap() };
    let rows = [
        ("Squash", HookedCommitSquashError::Squash(squash()), squash_error_report("squash", &squash())),
        (
            "Refused",
            HookedCommitSquashError::Refused(HookedCommitRefusal {
                hook: "pre-commit",
                code: 7,
                output: "out\nerr\n".to_string(),
            }),
            refused(
                &[
                    "the pre-commit hook refused the commit, exit 7",
                    "no squash commit was written and no ref moved",
                    "output: out",
                    "output: err",
                ],
                "whoever maintains the pre-commit hook",
                "fix what the pre-commit hook reports, then ccwuji squash again",
                vec![
                    ("hook".to_string(), OutValue::Text("pre-commit".to_string())),
                    ("code".to_string(), OutValue::Number(7)),
                    ("output".to_string(), OutValue::Text("out\nerr\n".to_string())),
                ],
            ),
        ),
        (
            "Unreadable",
            HookedCommitSquashError::Unreadable {
                part: WUJI_ZONE_KEY.to_string(),
                message: "a long hooked message".to_string(),
            },
            refused(
                &[
                    &format!("the commit hooks left a squash message whose {WUJI_ZONE_KEY} does not read back"),
                    "no ref moved",
                ],
                "whoever maintains the commit-msg hook",
                "repeat ccwuji squash; if it fails again, the commit message part named is unreadable",
                Vec::new(),
            ),
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(hooked_squash_error_report("squash", &error), expected, "{name}");
    }
}
