use ccvcslib::{PushOutcome as VcsPushOutcome, PushRefusal as VcsPushRefusal};

use crate::push_outcome_from_vcs::push_outcome_from_vcs;
use crate::{PushOutcome, PushRefusal};

#[test]
fn converts_push_outcomes() {
    let refused = |refusal| VcsPushOutcome::Refused(refusal);
    let cases = [
        ("pushed", VcsPushOutcome::Pushed, PushOutcome::Pushed),
        ("up to date", VcsPushOutcome::UpToDate, PushOutcome::UpToDate),
        ("stale", refused(VcsPushRefusal::Stale), PushOutcome::Refused(PushRefusal::StaleLease)),
        ("not fast-forward", refused(VcsPushRefusal::NotFastForward), PushOutcome::Refused(PushRefusal::NonFastForward)),
        ("hook declined", refused(VcsPushRefusal::HookDeclined), PushOutcome::Refused(PushRefusal::Hook)),
        (
            "other",
            refused(VcsPushRefusal::Other("[remote rejected] (unpacker error)".into())),
            PushOutcome::Refused(PushRefusal::Other("[remote rejected] (unpacker error)".into())),
        ),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(push_outcome_from_vcs(outcome), expected, "{name}");
    }
}
