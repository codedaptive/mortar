//! Undo's and restore's refusal of a planned move of an evidence record, decided before anything is written.
//! Pure; refuse_evidence_moves_tests covers it.

use crate::store::{OplogError, RefMove};

/// Where evidence records live (SPEC-land 10). The trailing slash makes the match a whole path component:
/// `refs/wuji/evidencex/a` and the bare `refs/wuji/evidence` are not evidence records.
const EVIDENCE_PREFIX: &str = "refs/wuji/evidence/";

/// The first move in `moves`, in order, whose ref is under `refs/wuji/evidence/` is `EvidenceRecord` naming that
/// ref, whatever the move (create, update or delete): an evidence record is never moved. Reads and writes nothing.
pub(crate) fn refuse_evidence_moves(moves: &[RefMove]) -> Result<(), OplogError> {
    match moves.iter().find(|m| m.refname.starts_with(EVIDENCE_PREFIX)) {
        Some(m) => Err(OplogError::EvidenceRecord {
            refname: m.refname.clone(),
        }),
        None => Ok(()),
    }
}
