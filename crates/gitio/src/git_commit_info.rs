//! Git::commit_info: one commit's tree, parents, author and message. It asks ccvcslib's question 39 (`commit_details`)
//! in the repository and converts the answer with commit_info_from_details (commit_info_from_details_tests.rs).

use crate::commit_info_from_details::commit_info_from_details;
use crate::{CommitInfo, Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// The tree, parents, author and message of `commit`, as CommitInfo says: what the object stores, the author as
    /// git reads it and the message re-encoded under a non-UTF-8 `encoding` header. An id that names no commit (such
    /// as a tree or a tag), an unknown id, a commit with no author or committer line or with unterminated headers, and
    /// an author, committer or message that is not UTF-8 are errors with no code.
    pub fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError> {
        commit_info_from_details(GitVcs::default().commit_details(&self.repo, &Revision(commit.as_str().to_string()))?)
    }
}
