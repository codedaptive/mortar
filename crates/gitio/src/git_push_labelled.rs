//! Git::push_labelled: set or delete refs on a remote under an operation label. It asks ccvcslib's question 69
//! (`push_refs`) in the repository and converts the answers. tests/land_ops/push.rs covers the label reaching the
//! local and remote hooks.

use crate::label_for_vcs::label_for_vcs;
use crate::push_outcome_from_vcs::push_outcome_from_vcs;
use crate::ref_pushes_from_push_refs::ref_pushes_from_push_refs;
use crate::{Git, GitError, OperationLabel, PushOutcome, PushRef};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// Pushes every ref in `refs` to `remote` as push does, with `label`, when given, set on the run's environment:
    /// git passes it to the local pre-push hook and, for a local remote, to the remote's receive hooks. An empty
    /// `refs` is an empty answer with nothing run or checked, the label included. Refused before git runs: a label
    /// ccvcslib does not set ("label not allowed"), then the refusals push names.
    pub fn push_labelled(
        &self,
        remote: &str,
        refs: &[PushRef],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, GitError> {
        Ok(GitVcs::default()
            .push_refs(&self.repo, remote, &ref_pushes_from_push_refs(refs), label_for_vcs(label).as_ref())?
            .into_iter()
            .map(push_outcome_from_vcs)
            .collect())
    }
}
