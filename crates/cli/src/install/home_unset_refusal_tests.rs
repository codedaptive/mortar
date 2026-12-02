//! Refusal when the home folder's variable (HOME_VAR, pinned by home_var_tests) is not set.

use crate::home::HOME_VAR;
use crate::report::{ExitCode, Report};
use super::home_unset_refusal;

#[test]
fn refusal_names_verb_owner_and_home_var() {
    let rows = [("install", "the person installing Wuji"), ("uninstall", "the person uninstalling Wuji")];
    for (verb, owner) in rows {
        assert_eq!(home_unset_refusal(verb, owner), Report {
            verb: verb.into(), exit: ExitCode::Refused, outcome: "refused".into(),
            lines: vec![format!("{HOME_VAR} is not set or is empty"), "nothing changed".into()],
            owner: Some(owner.into()), next: format!("set {HOME_VAR}, then repeat"), fields: vec![],
        }, "{verb}");
    }
}
