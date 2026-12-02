//! moves_store: every verb that reads the store moves it first; install, uninstall and guard-hook do not
//! (SPEC-oplog "The rename's move", When).

use super::moves_store;
use crate::args::{find_verb, VerbKind};

#[test]
fn moves_store_by_kind_and_by_verb() {
    let kinds = [
        (VerbKind::Agent, true),
        (VerbKind::Harness, true),
        (VerbKind::ReadOnly, true),
        (VerbKind::Setup, false),
        (VerbKind::Hook, false),
    ];
    for (kind, expected) in kinds {
        assert_eq!(moves_store(kind), expected, "{kind:?}");
    }
    let verbs = [
        ("install", false),
        ("uninstall", false),
        ("guard-hook", false),
        ("log", true),
        ("status", true),
        ("join", true),
        ("guard", true),
        ("init", true),
    ];
    for (name, expected) in verbs {
        let verb = find_verb(name).unwrap_or_else(|| panic!("{name} is not in the verb table"));
        assert_eq!(moves_store(verb.kind), expected, "{name}");
    }
}
