//! Git::update_refs_labelled: move several refs at once, all or none, under an operation label. It asks ccvcslib's
//! question 52 (`move_refs`) in the repository and converts the answer. tests/typed/op_label.rs covers the label
//! reaching the reference-transaction hook of its run only.

use crate::label_for_vcs::label_for_vcs;
use crate::ref_moves_from_updates::ref_moves_from_updates;
use crate::update_refs_outcome_from_move::update_refs_outcome_from_move;
use crate::{Git, GitError, OperationLabel, RefUpdate, UpdateRefsOutcome};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// Moves every ref in `updates` or none of them, each only if it holds its expected old value. An empty list is
    /// Updated with nothing run or checked, the label included. Returns Stale naming the first ref in update order
    /// not at its expected value; any other failure is returned as a GitError, among them, before git runs, a label
    /// ccvcslib does not set ("label not allowed"), a name not under `refs/` or given twice, and the delete of a ref
    /// that must not exist (an all-zero `new` with `old` None). `label`, when given, is set on the run's environment,
    /// so git's hooks see it.
    pub fn update_refs_labelled(
        &self,
        updates: &[RefUpdate],
        label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        Ok(update_refs_outcome_from_move(GitVcs::default().move_refs(
            &self.repo,
            &ref_moves_from_updates(updates),
            label_for_vcs(label).as_ref(),
        )?))
    }
}
