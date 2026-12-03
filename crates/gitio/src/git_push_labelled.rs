//! Git::push_labelled: set or delete refs on a remote under an operation label, one by one or all or none. It asks
//! ccvcslib's question 69 (`push_refs`), or 69a (`push_refs_atomic`) for an atomic push, in the repository and
//! converts the answers. tests/land_ops/push.rs covers the label reaching the local and remote hooks, the atomic
//! push's all or none, and a remote that does not take atomic pushes.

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
    ///
    /// `atomic` true pushes every ref or none, as `git push --atomic` does: when git refuses one ref, the remote keeps
    /// every ref as it was: the ref git refused carries its own reason, and each other ref is
    /// `Other("atomic push failed")` unless it already holds the pushed id, which is UpToDate. A remote that does not
    /// take atomic pushes is an error carrying git's stderr and exit code, and no ref is pushed one by one.
    pub fn push_labelled(
        &self,
        remote: &str,
        refs: &[PushRef],
        label: Option<&OperationLabel>,
        atomic: bool,
    ) -> Result<Vec<PushOutcome>, GitError> {
        let vcs = GitVcs::default();
        let pushes = ref_pushes_from_push_refs(refs);
        let label = label_for_vcs(label);
        let outcomes = if atomic {
            vcs.push_refs_atomic(&self.repo, remote, &pushes, label.as_ref())?
        } else {
            vcs.push_refs(&self.repo, remote, &pushes, label.as_ref())?
        };
        Ok(outcomes.into_iter().map(push_outcome_from_vcs).collect())
    }
}
