//! Git::merge_tree: merge two commits into a tree without touching any folder. It asks ccvcslib's question 55
//! (`merge_trees`) in the repository and converts the answer (merge_tree_outcome_from_merge).

use crate::merge_tree_outcome_from_merge::merge_tree_outcome_from_merge;
use crate::{Git, GitError, MergeTreeOutcome, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// Merges `theirs` into `ours` (from `merge_base` when given, else git's own merge base), reading merge
    /// attributes from `attr_source`. Writes the merged tree object either way and returns it, with the conflicted
    /// files when there are conflicts. A conflicted path may be absent from the written tree: a rename/rename
    /// conflict writes it under each new name instead. A conflicted path that is not UTF-8 is an error.
    pub fn merge_tree(
        &self,
        attr_source: &Oid,
        merge_base: Option<&Oid>,
        ours: &Oid,
        theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        merge_tree_outcome_from_merge(GitVcs::default().merge_trees(
            &self.repo,
            &Revision(ours.as_str().to_string()),
            &Revision(theirs.as_str().to_string()),
            merge_base.map(|base| Revision(base.as_str().to_string())),
            &Revision(attr_source.as_str().to_string()),
        )?)
    }
}
