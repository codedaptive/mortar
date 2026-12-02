//! The moves of the refs step, planned from the old refs as listed.

use gitio::Oid;

use super::renamed_ref_name;
use crate::store::{OplogError, RefMove};
use crate::undo::zero_oid_like;

/// For each old ref, in the given order: a create of its new name at its value (expected absent), then a delete of
/// it (expected at its value, set to zeros of its id's length). A ref under neither old prefix is skipped. The Err
/// is zero_oid_like's, which an Oid's own length never gets.
pub(crate) fn rename_ref_moves(refs: &[(Oid, String)]) -> Result<Vec<RefMove>, OplogError> {
    let mut moves = Vec::with_capacity(refs.len() * 2);
    for (oid, old) in refs {
        let Some(new) = renamed_ref_name(old) else { continue };
        moves.push(RefMove { refname: new, old: None, new: oid.clone() });
        moves.push(RefMove { refname: old.clone(), old: Some(oid.clone()), new: zero_oid_like(oid)? });
    }
    Ok(moves)
}
