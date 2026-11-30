use crate::replay_outcome_from_vcs::replay_outcome_from_vcs;
use crate::{Oid, RefUpdate, ReplayOutcome};
use ccvcslib::{Expected, RefMove, Revision};

const OLD: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW: &str = "abcdef0123456789abcdef0123456789abcdef01";

#[test]
fn converts_replay_outcomes() {
    let movement = |name: &str, expected| RefMove { name: name.into(), expected, new: Some(Revision(NEW.into())) };
    let update = |refname: &str, old: Option<&str>| RefUpdate {
        refname: refname.into(),
        new: Oid::parse(NEW).unwrap(),
        old: old.map(|id| Oid::parse(id).unwrap()),
    };
    let cases = [
        ("conflicted", ccvcslib::ReplayOutcome::Conflicted, ReplayOutcome::Conflicted),
        ("no moves", ccvcslib::ReplayOutcome::Moves(Vec::new()), ReplayOutcome::Replayed(Vec::new())),
        (
            "moves in order, old kept",
            ccvcslib::ReplayOutcome::Moves(vec![
                movement("refs/heads/z", Expected::At(Revision(OLD.into()))),
                movement("refs/heads/a", Expected::MustNotExist),
            ]),
            ReplayOutcome::Replayed(vec![update("refs/heads/z", Some(OLD)), update("refs/heads/a", None)]),
        ),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(replay_outcome_from_vcs(outcome), Ok(expected), "{name}");
    }
}

#[test]
fn refuses_a_proposed_delete() {
    let delete = RefMove { name: "refs/heads/topic".into(), expected: Expected::At(Revision(OLD.into())), new: None };
    let error = replay_outcome_from_vcs(ccvcslib::ReplayOutcome::Moves(vec![delete])).unwrap_err();
    assert_eq!((error.code, error.stderr.as_str()), (None, "replay proposed deleting refs/heads/topic"));
}
