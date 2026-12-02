//! Tests of install_report: outcome by steps, a line and a JSON object per item, the plan's next.

use std::path::PathBuf;

use super::{install_report, InstallItem, InstallPlan, InstallStep};
use crate::report::{ExitCode, OutValue};

fn plan(steps: Vec<InstallStep>) -> InstallPlan {
    InstallPlan {
        steps,
        items: vec![
            InstallItem {
                action: "placed".to_string(),
                path: PathBuf::from("/h/.local/bin/ccwuji"),
                to: None,
                note: String::new(),
            },
            InstallItem {
                action: "wiring skipped".to_string(),
                path: PathBuf::new(),
                to: None,
                note: "none picked".to_string(),
            },
        ],
        next: "ccwuji init, in the repository Wuji is to keep".to_string(),
    }
}

#[test]
fn steps_make_it_installed_with_a_line_and_object_per_item() {
    let step = InstallStep::PlaceBinary { from: PathBuf::from("/src/ccwuji"), to: PathBuf::from("/h/.local/bin/ccwuji") };
    let report = install_report(&plan(vec![step]));
    assert_eq!(report.verb, "install");
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "installed");
    assert_eq!(report.lines, ["placed /h/.local/bin/ccwuji", "wiring skipped: none picked"]);
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "ccwuji init, in the repository Wuji is to keep");
    let items = vec![
        r#"{"action":"placed","path":"/h/.local/bin/ccwuji","note":""}"#.to_string(),
        r#"{"action":"wiring skipped","path":"","note":"none picked"}"#.to_string(),
    ];
    assert_eq!(report.fields, [("items".to_string(), OutValue::Raw(items))]);
}

#[test]
fn no_step_is_already_installed() {
    let report = install_report(&plan(Vec::new()));
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "already-installed");
}
