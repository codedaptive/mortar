//! Git::update_refs: move several refs at once, all or none, with no operation label. Its conversions are covered by
//! ref_moves_from_updates_tests and update_refs_outcome_from_move_tests; ccvcslib's tests prove the transaction.

use crate::{Git, GitError, RefUpdate, UpdateRefsOutcome};

impl Git {
    /// Moves every ref in `updates` or none of them, each only if it holds its expected old value. Returns Stale
    /// naming the first refused ref in update order; any other failure is returned as a GitError. The same as
    /// update_refs_labelled with no label.
    pub fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
        self.update_refs_labelled(updates, None)
    }
}
