//! push_refusal: no outcomes, only Pushed and UpToDate, Refused among others (the first one wins), and an atomic
//! push's stand-in passed over for the ref git refused for its own reason.

use super::push_refusal;
use gitio::{PushLease, PushOutcome, PushRef, PushRefusal};

const BRANCH: &str = "refs/heads/main";
const TIP_RECORD: &str = "refs/wuji/evidence/1111111111111111111111111111111111111111/ccjin-proven";
const SQUASH_RECORD: &str = "refs/wuji/evidence/2222222222222222222222222222222222222222/approval";

fn pushes(names: &[&str]) -> Vec<PushRef> {
    names.iter().map(|name| PushRef { refname: name.to_string(), new: None, lease: PushLease::Absent }).collect()
}

fn atomic_failed() -> PushOutcome {
    PushOutcome::Refused(PushRefusal::Other("atomic push failed".to_string()))
}

/// A case: its name, the input, and the answer the contract gives.
type Row = (&'static str, Vec<PushOutcome>, Option<(&'static str, PushRefusal)>);

#[test]
fn push_refusal_names_the_ref_refused_for_its_own_reason() {
    let three = [BRANCH, TIP_RECORD, SQUASH_RECORD];
    let rows: Vec<Row> = vec![
        ("no outcomes", vec![], None),
        ("pushed and up to date", vec![PushOutcome::Pushed, PushOutcome::UpToDate, PushOutcome::Pushed], None),
        (
            "one refused among others",
            vec![PushOutcome::UpToDate, PushOutcome::Refused(PushRefusal::StaleLease), PushOutcome::Pushed],
            Some((TIP_RECORD, PushRefusal::StaleLease)),
        ),
        (
            "the first of two own refusals",
            vec![
                PushOutcome::Pushed,
                PushOutcome::Refused(PushRefusal::Hook),
                PushOutcome::Refused(PushRefusal::Other("[rejected] (fetch first)".to_string())),
            ],
            Some((TIP_RECORD, PushRefusal::Hook)),
        ),
        (
            "atomic: the stand-ins before it are passed over",
            vec![atomic_failed(), atomic_failed(), PushOutcome::Refused(PushRefusal::StaleLease)],
            Some((SQUASH_RECORD, PushRefusal::StaleLease)),
        ),
        (
            "atomic: only stand-ins, the first one",
            vec![PushOutcome::UpToDate, atomic_failed(), atomic_failed()],
            Some((TIP_RECORD, PushRefusal::Other("atomic push failed".to_string()))),
        ),
    ];
    for (case, outcomes, expected) in rows {
        let expected = expected.map(|(refname, refusal)| (refname.to_string(), refusal));
        assert_eq!(push_refusal(&pushes(&three), outcomes), expected, "{case}");
    }
}
