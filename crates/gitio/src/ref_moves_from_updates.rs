//! ref_moves_from_updates: gitio's ref updates as ccvcslib's moves for question 52 (`move_refs`).

use crate::{Oid, RefUpdate};
use ccvcslib::{Expected, RefMove, Revision};

/// One move per update, in order. An all-zero `new` deletes the ref (None), git's meaning of that value. `old` None,
/// or an all-zero `old` (git's spelling of "must not exist"), is MustNotExist; any other `old` is At that id.
pub(crate) fn ref_moves_from_updates(updates: &[RefUpdate]) -> Vec<RefMove> {
    updates
        .iter()
        .map(|update| RefMove {
            name: update.refname.clone(),
            expected: match update.old.as_ref().filter(|old| !is_zero(old)) {
                Some(old) => Expected::At(revision(old)),
                None => Expected::MustNotExist,
            },
            new: (!is_zero(&update.new)).then(|| revision(&update.new)),
        })
        .collect()
}

fn is_zero(oid: &Oid) -> bool {
    oid.as_str().bytes().all(|byte| byte == b'0')
}

fn revision(oid: &Oid) -> Revision {
    Revision(oid.as_str().to_string())
}
