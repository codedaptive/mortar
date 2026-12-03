//! push_outcome_from_vcs: one of ccvcslib's question 69 (`push_refs`) or 69a (`push_refs_atomic`) outcomes as gitio's
//! PushOutcome.

use crate::{PushOutcome, PushRefusal};
use ccvcslib::{PushOutcome as VcsPushOutcome, PushRefusal as VcsPushRefusal};

/// Pushed and UpToDate as they are; a refusal by its reason: Stale is StaleLease, NotFastForward is NonFastForward,
/// HookDeclined is Hook, and Other keeps git's summary verbatim.
pub(crate) fn push_outcome_from_vcs(outcome: VcsPushOutcome) -> PushOutcome {
    match outcome {
        VcsPushOutcome::Pushed => PushOutcome::Pushed,
        VcsPushOutcome::UpToDate => PushOutcome::UpToDate,
        VcsPushOutcome::Refused(refusal) => PushOutcome::Refused(match refusal {
            VcsPushRefusal::Stale => PushRefusal::StaleLease,
            VcsPushRefusal::NotFastForward => PushRefusal::NonFastForward,
            VcsPushRefusal::HookDeclined => PushRefusal::Hook,
            VcsPushRefusal::Other(summary) => PushRefusal::Other(summary),
        }),
    }
}
