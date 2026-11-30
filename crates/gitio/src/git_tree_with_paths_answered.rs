//! Git::tree_with_paths_answered: a tree made of a base tree with some paths' entries taken from another tree, each
//! failure typed apart. It asks ccvcslib's question 59 (`tree_with_paths`) in the repository and reads the answer
//! with tree_with_paths_answer_from_vcs. Its ZIT (tests/typed_refusals/tree_with_paths_answered.rs) covers a killed
//! git arriving as Git.

use crate::path_text::path_text;
use crate::tree_with_paths_answer_from_vcs::tree_with_paths_answer_from_vcs;
use crate::{Git, Oid, TreeWithPathsAnswerError};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::PathBuf;

impl Git {
    /// `base`'s tree with each of `paths` taking its entry (mode and object) from `from`, and a path `from` lacks
    /// removed: the same tree, and the same refusals, as tree_with_paths_typed, except a path that is not UTF-8, which
    /// tree_with_paths_typed takes and this refuses as Git (path_text's refusal) before anything runs. Built in a
    /// temporary index, so the folder's index and files are untouched; writes objects, moves no ref. A path starting
    /// with '-' is taken as it is. A refusal of the paths is
    /// Refused; an answer from git ccvcslib cannot use is Unreadable; git's own failure, a git killed by a signal and
    /// a git that cannot run are Git.
    pub fn tree_with_paths_answered(
        &self,
        base: &Oid,
        from: &Oid,
        paths: &[PathBuf],
    ) -> Result<Oid, TreeWithPathsAnswerError> {
        let texts = paths
            .iter()
            .map(|path| path_text(path).map(str::to_string))
            .collect::<Result<Vec<_>, _>>()
            .map_err(TreeWithPathsAnswerError::Git)?;
        let (base, from) = (Revision(base.as_str().to_string()), Revision(from.as_str().to_string()));
        tree_with_paths_answer_from_vcs(GitVcs::default().tree_with_paths(&self.repo, &base, &from, &texts))
    }
}
