//! Git::update_refs: move several refs at once, all or none, with no operation label. It only runs git, so it has no
//! unit tests; tests/update_refs.rs covers it: a clean move of several refs, and a stale expected value answering
//! Stale naming the ref with nothing moved.

use crate::{Git, GitError, RefUpdate, UpdateRefsOutcome};

impl Git {
    /// Moves every ref in `updates` or none of them, each only if it holds its expected old value. Returns Stale
    /// naming the first refused ref in update order; any other failure is returned as a GitError. The same as
    /// update_refs_labelled with no label.
    pub fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
        self.update_refs_labelled(updates, None)
    }
}
