//! push_refusal: the refusal among a push's per-ref outcomes, and the ref it names. push_refusal_tests covers it.

use gitio::{PushOutcome, PushRef, PushRefusal};

/// What an atomic push answers for each ref it left unpushed because another ref was refused.
const ATOMIC_STAND_IN: &str = "atomic push failed";

/// The outcomes are paired with `pushes` in order. None when every ref was Pushed or UpToDate. Otherwise the first
/// Refused ref whose refusal is git's own reason (not the atomic stand-in `Other("atomic push failed")`), or, when
/// every refusal is the stand-in, the first Refused ref: its refname and refusal.
pub(crate) fn push_refusal(pushes: &[PushRef], outcomes: Vec<PushOutcome>) -> Option<(String, PushRefusal)> {
    let refused: Vec<(String, PushRefusal)> = pushes
        .iter()
        .zip(outcomes)
        .filter_map(|(push, outcome)| match outcome {
            PushOutcome::Refused(refusal) => Some((push.refname.clone(), refusal)),
            PushOutcome::Pushed | PushOutcome::UpToDate => None,
        })
        .collect();
    let own = refused.iter().position(|(_, refusal)| *refusal != PushRefusal::Other(ATOMIC_STAND_IN.to_string()));
    refused.into_iter().nth(own.unwrap_or(0))
}
