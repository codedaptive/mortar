//! fetch_evidence: copies the remote's evidence records of one commit home, each created locally through the op log.
//! No unit test: it lists and fetches the remote's refs and writes the op log. Covered by the publish_zit test
//! evidence.rs a_moved_remote_with_its_evidence_is_taken_in_with_its_records (the local record at the remote's id,
//! listed by the pattern below).

use crate::evidence::{evidence_prefix, is_evidence_name};
use crate::landing::PublishError;
use crate::squash::LandRefs;
use gitio::{FetchRefOutcome, Git, Oid};
use oplog::{apply, new_op_id, unix_now, ChangeId, Op, RefMove};
use std::path::Path;

/// Lists the remote's refs matching `refs/wuji/evidence/<commit>/*` (git matches the pattern against the refname's
/// tail, and `*` spans the last part). For each listed ref under that prefix whose last part is an evidence name and
/// that is absent locally: fetches it onto `refs/wuji/fetched/evidence/<commit>/<name>` (gone from the remote by
/// then: skipped), then creates the local `refs/wuji/evidence/<commit>/<name>` at the fetched id through one
/// `evidence-fetched` op that requires it absent, as the guard allows only Wuji's own op to create a record. A
/// record created meanwhile (the op Failed or Repeated) is left as it is: records never move. Git failures are Git,
/// op log failures Oplog.
pub(crate) fn fetch_evidence(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    commit: &Oid,
    change_id: &ChangeId,
    actor: &str,
) -> Result<(), PublishError> {
    let prefix = evidence_prefix(commit);
    let listed = git.ls_remote(&refs.remote, &[format!("{prefix}*")]).map_err(PublishError::Git)?;
    for (_, refname) in listed {
        let Some(name) = refname.strip_prefix(&prefix).filter(|name| is_evidence_name(name)) else {
            continue;
        };
        if git.read_ref(&refname).map_err(PublishError::Git)?.is_some() {
            continue;
        }
        let fetched = format!("refs/wuji/fetched/evidence/{commit}/{name}");
        let outcome = git.fetch_ref(&refs.remote, &refname, &fetched).map_err(PublishError::Git)?;
        if outcome == FetchRefOutcome::MissingSource {
            continue;
        }
        let Some(record) = git.read_ref(&fetched).map_err(PublishError::Git)? else {
            continue;
        };
        let op = Op {
            op_id: new_op_id(),
            key: format!("evidence-fetched:{refname}:{record}"),
            kind: "evidence-fetched".to_string(),
            actor: actor.to_string(),
            reason: format!("evidence-fetched {change_id} creates {refname} at {record}"),
            at: unix_now(),
            moves: vec![RefMove { refname, old: None, new: record }],
        };
        apply(git, common, &op).map_err(PublishError::Oplog)?;
    }
    Ok(())
}
