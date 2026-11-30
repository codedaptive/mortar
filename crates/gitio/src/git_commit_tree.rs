//! Git::commit_tree: write a commit object. It asks ccvcslib's question 54 (`commit_tree`) in the repository and
//! converts the id; vcs_person_tests cover the identity conversion.

use crate::oid_from_revision::oid_from_revision;
use crate::vcs_person::vcs_person;
use crate::{Git, GitError, Oid, Person};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::time::SystemTime;

impl Git {
    /// Writes a commit of `tree` with `parents` in order and `message` as given, and returns its id. A None author
    /// or committer leaves that identity to git's own settings; a person with no date is recorded at the current
    /// time. No ref moves and no hook runs. Refused before git runs: a message holding NUL, and a name or email
    /// holding `<`, `>`, a line break or NUL, or a date holding a line break or NUL.
    pub fn commit_tree(
        &self,
        tree: &Oid,
        parents: &[Oid],
        message: &str,
        author: Option<&Person>,
        committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        let now = SystemTime::now();
        oid_from_revision(GitVcs::default().commit_tree(
            &self.repo,
            &Revision(tree.as_str().to_string()),
            &parents.iter().map(|parent| Revision(parent.as_str().to_string())).collect::<Vec<_>>(),
            message,
            author.map(|person| vcs_person(person, now)),
            committer.map(|person| vcs_person(person, now)),
        )?)
    }
}
