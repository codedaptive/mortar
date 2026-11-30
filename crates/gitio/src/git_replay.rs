//! Git::replay: replay a branch's commits onto a new base, moving no ref. It asks ccvcslib's question 56
//! (`replay_onto`) in the repository and converts the answer (replay_outcome_from_vcs).

use crate::replay_outcome_from_vcs::replay_outcome_from_vcs;
use crate::{Git, GitError, Oid, ReplayOutcome};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// Replays the commits of `base..tip_ref` onto `onto`, reading merge attributes from `attr_source`, and returns the
    /// ref moves that would finish it (pass them to `update_refs`), or Conflicted. `tip_ref` must be a full ref name
    /// such as `refs/heads/topic`: any other is an error before git runs, as is a git with no replay command. Writes
    /// commits; moves no ref.
    pub fn replay(&self, attr_source: &Oid, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
        replay_outcome_from_vcs(GitVcs::default().replay_onto(
            &self.repo,
            &Revision(base.as_str().to_string()),
            tip_ref,
            &Revision(onto.as_str().to_string()),
            &Revision(attr_source.as_str().to_string()),
        )?)
    }
}
