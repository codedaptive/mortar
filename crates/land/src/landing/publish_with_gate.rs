//! publish_with_gate: publish's steps, with a gate that may refuse before the landing is published and before a
//! remote someone else moved is taken in. It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it runs git, reads the landing state and writes the op log; decide_publish_tests covers its
//! decisions. Covered through publish and publish_with_push by the publish_zit tests publish_with_push.rs lists, and
//! through publish_checked by publish_zit's evidence.rs.

use crate::landing::{
    advance_origin, back_out_onto, decide_publish, fetch_origin, finish_publish, push_landed, push_landing,
    read_push_intent, read_resolved_landing_state, remote_origin, settle_push_intent, LandingState, PublishAnswer,
    PublishError, PublishGate, PublishOutcome, PublishStep, PushIntentState, PushResult,
};
use crate::squash::{read_tip, LandRefs};
use gitio::{Git, Oid};
use oplog::OpPhase;
use std::ops::ControlFlow;
use std::path::Path;

/// With no landing state: NothingToPublish, the remote not contacted. Otherwise, with expected = the state's
/// origin_at_start and new = its newest member's integration (the state comes resolved from
/// read_resolved_landing_state), the local origin tip decides (decide_publish).
///
/// Push on: the remote is read only when the local origin is at expected. A remote at or past new (push_landed: new
/// is its ancestor, so our push landed and someone pushed on top) counts as at new. Once read, a push intent for
/// this move left open by an earlier run is closed from it first (settle_push_intent): done when the remote is at or
/// past new, else failed. Cleanup and BackOut read no remote: a push-on run that moved the local origin had closed
/// its push intent already, and a push-off run's repeat has none, so its clean-up finishes without a push. Then:
/// push new leased at expected with the batch's evidence refs (push_landing), move the local origin to new, delete
/// each member's squash ref in landing order (finish_publish) and remove the state: Published { origin: new }. One
/// push and one origin move serve the whole batch. A remote already at or past new skips the push; a local origin
/// already at new does only the clean-up. A remote someone else moved (seen before the push or after it was
/// refused) is fetched with its evidence refs, the local origin fast-forwarded to it and the landing backed out onto
/// it: OriginMoved { found }. A local origin at neither expected nor new (a publish killed after that fast-forward)
/// finishes the back-out onto it. A remote with no origin branch is RemoteMissing.
///
/// Push off (SPEC 04 "publish with push off"): no push, no remote intent, the remote is never read and nothing is
/// fetched; only the op log is read for this publish's push intent. While that intent is open (a push-on run killed
/// between its steps): PushIntent { phase: Intent }, nothing changed. Otherwise a local origin at expected moves to
/// new and the clean-up runs: Published { origin: new }; one already at new does only the clean-up: Published; one
/// anywhere else has the landing backed out onto it: OriginMoved { found: the local origin }.
///
/// `gate` is asked Publish before the push, and before step 2 with push off (that run publishes now); never on a
/// push-on Advance (the push already landed), Cleanup or BackOut. It is asked Fetched after a moved remote is
/// fetched and before the local origin moves. Break(refusal) answers Err(refusal) at once: nothing more is pushed or
/// moved, and the landing state stays.
///
/// `pushed` is true only when the answer is Published and this publish's push intent, read after the step, closed
/// done, on either setting. The origin never moves backward: every local origin move is protected, the push leased.
pub(crate) fn publish_with_gate<R>(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    gate: impl Fn(PublishGate<'_>) -> Result<ControlFlow<R>, PublishError>,
) -> Result<Result<PublishOutcome, R>, PublishError> {
    let common = git.common_dir().map_err(PublishError::Git)?;
    let Some(state) = read_resolved_landing_state(git, &common, refs)? else {
        return Ok(Ok(PublishOutcome { answer: PublishAnswer::NothingToPublish, pushed: false }));
    };
    let local = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let intent = read_push_intent(&common, refs, &state)?;
    let remote = if push && local == state.origin_at_start { read_remote(git, &common, refs, &state)? } else { None };
    let step = decide_publish(push, &intent, remote.as_ref(), &local, Some(&state));
    if matches!(step, PublishStep::Push) || (!push && step == PublishStep::Advance) {
        if let ControlFlow::Break(refusal) = gate(PublishGate::Publish { state: &state })? {
            return Ok(Err(refusal));
        }
    }
    let origin_moved = || -> Result<Result<PublishAnswer, R>, PublishError> {
        match fetch_origin(git, &common, refs, &local, &state.newest.change_id, actor, &gate)? {
            Ok(found) => Ok(Ok(backed_out_onto(git, refs, actor, found)?)),
            Err(refusal) => Ok(Err(refusal)),
        }
    };
    let answer = match step {
        PublishStep::Nothing => Ok(PublishAnswer::NothingToPublish),
        PublishStep::Push => match push_landing(git, &common, refs, &state, actor)? {
            PushResult::Pushed => Ok(advanced(git, &common, refs, &state, actor)?),
            PushResult::Moved => origin_moved()?,
        },
        PublishStep::Advance => Ok(advanced(git, &common, refs, &state, actor)?),
        PublishStep::Cleanup => {
            finish_publish(git, &common, &state, actor)?;
            Ok(PublishAnswer::Published { origin: state.newest.integration.clone() })
        }
        PublishStep::FetchOrigin => origin_moved()?,
        PublishStep::BackOut { onto } => Ok(backed_out_onto(git, refs, actor, onto)?),
        PublishStep::RemoteMissing => {
            return Err(PublishError::RemoteMissing {
                remote: refs.remote.clone(),
                refname: format!("refs/heads/{}", refs.origin_branch),
            })
        }
        PublishStep::PushOpen { op_id } => return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }),
    };
    let answer = match answer {
        Ok(answer) => answer,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let pushed = matches!(answer, PublishAnswer::Published { .. })
        && read_push_intent(&common, refs, &state)? == PushIntentState::Done;
    Ok(Ok(PublishOutcome { answer, pushed }))
}

/// The remote's origin as decide_publish takes it, after settling a push intent left open (settle_push_intent):
/// the integration commit when the push landed (push_landed), else the remote as read.
fn read_remote(git: &Git, common: &Path, refs: &LandRefs, state: &LandingState) -> Result<Option<Oid>, PublishError> {
    let remote = remote_origin(git, refs)?;
    let landed = push_landed(git, refs, remote.as_ref(), &state.origin_at_start, &state.newest.integration)?;
    settle_push_intent(common, refs, state, remote.as_ref(), landed)?;
    Ok(if landed { Some(state.newest.integration.clone()) } else { remote })
}

/// Step 2 moves the local origin from expected to new, then the clean-up: Published { origin: new }. Push on, the
/// remote is at or past new; push off, the remote is not consulted.
fn advanced(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
) -> Result<PublishAnswer, PublishError> {
    advance_origin(git, common, refs, state, actor)?;
    finish_publish(git, common, state, actor)?;
    Ok(PublishAnswer::Published { origin: state.newest.integration.clone() })
}

/// Integration put on the local origin tip `found` and the landing state removed: OriginMoved { found }.
fn backed_out_onto(git: &Git, refs: &LandRefs, actor: &str, found: Oid) -> Result<PublishAnswer, PublishError> {
    back_out_onto(git, refs, actor, Some(&found)).map_err(PublishError::Land)?;
    Ok(PublishAnswer::OriginMoved { found })
}
