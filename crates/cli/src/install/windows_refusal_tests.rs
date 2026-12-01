//! Refusal of install and uninstall on Windows.

use crate::report::{ExitCode, Report};
use super::windows_refusal;

#[test]
fn refusal_only_on_windows() {
    let rows: [(&str, &str, bool, Option<Report>); 3] = [
        ("install", "the person installing Mortar", true, Some(Report {
            verb: "install".into(), exit: ExitCode::Refused, outcome: "refused".into(),
            lines: vec!["install has no Windows form yet".into(), "nothing changed".into()],
            owner: Some("the person installing Mortar".into()), next: "run mortar from where it is".into(),
            fields: vec![],
        })),
        ("uninstall", "the person uninstalling Mortar", true, Some(Report {
            verb: "uninstall".into(), exit: ExitCode::Refused, outcome: "refused".into(),
            lines: vec!["install has no Windows form yet".into(), "nothing changed".into()],
            owner: Some("the person uninstalling Mortar".into()), next: "run mortar from where it is".into(),
            fields: vec![],
        })),
        ("install", "the person installing Mortar", false, None),
    ];
    for (verb, owner, on_windows, expected) in rows {
        assert_eq!(windows_refusal(verb, owner, on_windows), expected, "{verb} on_windows={on_windows}");
    }
}
