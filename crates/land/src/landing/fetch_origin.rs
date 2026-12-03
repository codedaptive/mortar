//! fetch_origin: brings the remote's moved origin branch home: fetches it with its evidence refs, asks the gate, and
//! fast-forwards the local origin onto it.
//! No unit test: it fetches from the remote and moves a ref through the op log. Covered by the publish_zit tests
//! a_remote_moved_by_someone_else_is_fetched_backed_out_onto_and_lands_again (local main at the other clone's
//! commit), and evidence.rs a_moved_remote_with_its_evidence_is_taken_in_with_its_records and
//! a_moved_remote_without_its_evidence_is_not_taken_in (the gate refusing, local main unmoved).

use crate::landing::{fetch_evidence, integration_op, landing_applied, PublishError, PublishGate};
use crate::squash::{read_tip, LandRefs};
use gitio::{FetchRefOutcome, Git, Oid};
use oplog::{apply_protected, new_op_id, unix_now, ChangeId, ProtectedRef};
use std::ops::ControlFlow;
use std::path::Path;

/// Fetches the remote's `refs/heads/<origin_branch>` onto `refs/wuji/fetched/<origin_branch>` (RemoteMissing when
/// the remote has none) and reads it as F, then F's evidence records the remote holds (fetch_evidence). `gate` is
/// asked Fetched { found: F }: Break(refusal) answers Err(refusal) with the local origin unmoved. Otherwise one
/// `publish-fetched` op, with the origin branch protected by `publish`, moves the local origin from `local` to F, so
/// it only ever moves forward: a fetched F that is not a descendant of `local` is refused (Land). Returns Ok(F).
pub(crate) fn fetch_origin<R>(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    local: &Oid,
    change_id: &ChangeId,
    actor: &str,
    gate: &impl Fn(PublishGate<'_>) -> Result<ControlFlow<R>, PublishError>,
) -> Result<Result<Oid, R>, PublishError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", refs.origin_branch);
    let outcome = git.fetch_ref(&refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Err(PublishError::RemoteMissing { remote: refs.remote.clone(), refname: origin_ref });
    }
    let found = read_tip(git, &fetched_ref).map_err(PublishError::Squash)?;
    fetch_evidence(git, common, refs, &found, change_id, actor)?;
    if let ControlFlow::Break(refusal) = gate(PublishGate::Fetched { found: &found })? {
        return Ok(Err(refusal));
    }
    let op = integration_op("publish-fetched", &origin_ref, local, &found, change_id, new_op_id(), actor, unix_now());
    let protected = [ProtectedRef { refname: origin_ref, by: "publish".to_string() }];
    landing_applied(apply_protected(git, common, &op, &protected)).map_err(PublishError::Land)?;
    Ok(Ok(found))
}
