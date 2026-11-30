//! replay_outcome_from_vcs: ccvcslib's answer to question 56 (`replay_onto`) as gitio's ReplayOutcome.

use crate::oid_from_revision::oid_from_revision;
use crate::{GitError, RefUpdate, ReplayOutcome};
use ccvcslib::{Expected, RefMove};

/// Moves is Replayed, one RefUpdate per move in order: the ref, the replayed commit as `new` and the value it held as
/// `old`; Conflicted stays Conflicted. A move with no new value (a delete) is refused naming its ref, since a replay
/// only proposes moves to replayed commits; an id that is not full is oid_from_revision's refusal.
pub(crate) fn replay_outcome_from_vcs(outcome: ccvcslib::ReplayOutcome) -> Result<ReplayOutcome, GitError> {
    match outcome {
        ccvcslib::ReplayOutcome::Moves(moves) => {
            moves.into_iter().map(update).collect::<Result<_, _>>().map(ReplayOutcome::Replayed)
        }
        ccvcslib::ReplayOutcome::Conflicted => Ok(ReplayOutcome::Conflicted),
    }
}

fn update(movement: RefMove) -> Result<RefUpdate, GitError> {
    let Some(new) = movement.new else {
        return Err(GitError::refusal(Vec::new(), format!("replay proposed deleting {}", movement.name)));
    };
    Ok(RefUpdate {
        refname: movement.name,
        new: oid_from_revision(new)?,
        old: match movement.expected {
            Expected::At(old) => Some(oid_from_revision(old)?),
            Expected::MustNotExist => None,
        },
    })
}
