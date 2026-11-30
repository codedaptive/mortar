//! merge_tree_outcome_from_merge: ccvcslib's answer to question 55 (`merge_trees`) as gitio's MergeTreeOutcome.

use crate::oid_from_revision::oid_from_revision;
use crate::{GitError, MergeTreeOutcome};
use ccvcslib::MergeOutcome;
use std::path::PathBuf;

/// Clean keeps its tree; Conflicted keeps its tree and each conflicted path, in order, as `files`. A tree that is not
/// a full id is oid_from_revision's refusal.
pub(crate) fn merge_tree_outcome_from_merge(outcome: MergeOutcome) -> Result<MergeTreeOutcome, GitError> {
    Ok(match outcome {
        MergeOutcome::Clean { tree } => MergeTreeOutcome::Clean(oid_from_revision(tree)?),
        MergeOutcome::Conflicted { tree, paths } => MergeTreeOutcome::Conflicted {
            tree: oid_from_revision(tree)?,
            files: paths.into_iter().map(PathBuf::from).collect(),
        },
    })
}
