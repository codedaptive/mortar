//! ref_pushes_from_push_refs: gitio's push refs as ccvcslib's pushes for question 69 (`push_refs`).

use crate::{PushLease, PushRef};
use ccvcslib::{PushCheck, RefPush, Revision};

/// One push per ref, in order: `new` as the local id (None deletes), and the lease as the check: Unleased is
/// FastForwardOnly (git's fast-forward rule alone), Absent is MustNotExist, At is At the same id.
pub(crate) fn ref_pushes_from_push_refs(refs: &[PushRef]) -> Vec<RefPush> {
    refs.iter()
        .map(|push_ref| RefPush {
            local: push_ref.new.as_ref().map(|oid| Revision(oid.as_str().to_string())),
            remote_ref: push_ref.refname.clone(),
            check: match &push_ref.lease {
                PushLease::Unleased => PushCheck::FastForwardOnly,
                PushLease::Absent => PushCheck::MustNotExist,
                PushLease::At(oid) => PushCheck::At(Revision(oid.as_str().to_string())),
            },
        })
        .collect()
}
