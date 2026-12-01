//! windows_refusal: The refusal of install or uninstall on Windows, where install has no form yet (SPEC-cli 07).
//! Pure: builds the report from its arguments; windows_refusal_tests pins its text.

use crate::report::{ExitCode, Report};

/// Refused (exit 3) for `verb` when `on_windows`: install has no Windows form yet, and nothing changed; `owner` is
/// who asked. None when not on Windows.
pub fn windows_refusal(verb: &str, owner: &str, on_windows: bool) -> Option<Report> {
    on_windows.then(|| Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["install has no Windows form yet".to_string(), "nothing changed".to_string()],
        owner: Some(owner.to_string()),
        next: "run mortar from where it is".to_string(),
        fields: Vec::new(),
    })
}
