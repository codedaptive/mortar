//! CheckedPublish: the answer of publish_checked and publish_with_push_checked. A bare type with no test of its own:
//! publish_zit's evidence.rs exercises each variant through those entries.

use gitio::Oid;

/// Done: the rule held and publish acted, answering `T`. NoRule: the config has no `evidence` key, so nothing was
/// read or written. EvidenceMissing: `commit` (the batch tip, or a member's squash) lacks `names` (in rule order), so
/// nothing was pushed or moved. OriginUnevidenced: someone else moved the remote's origin branch to `found`, which
/// lacks the rule's `publish` names `names`; the local origin was not moved and the landing is still in flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckedPublish<T> {
    Done(T),
    NoRule,
    EvidenceMissing { commit: Oid, names: Vec<String> },
    OriginUnevidenced { found: Oid, names: Vec<String> },
}
