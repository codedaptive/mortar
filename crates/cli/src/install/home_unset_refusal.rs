//! home_unset_refusal: The refusal of install or uninstall when the home folder's variable (HOME_VAR: HOME, or
//! USERPROFILE on Windows) is unset or empty.
//! Pure: builds the report from its arguments; home_unset_refusal_tests pins its text.

use crate::home::HOME_VAR;
use crate::report::{ExitCode, Report};

/// Refused (exit 3) for `verb`: HOME_VAR is not set or is empty, and nothing changed; `owner` is who must set it.
pub fn home_unset_refusal(verb: &str, owner: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("{HOME_VAR} is not set or is empty"), "nothing changed".to_string()],
        owner: Some(owner.to_string()),
        next: format!("set {HOME_VAR}, then repeat"),
        fields: Vec::new(),
    }
}
