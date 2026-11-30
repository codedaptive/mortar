//! Person: who wrote or committed a commit. A declaration only; vcs_person_tests exercises it.

/// A commit's author or committer, as Git::commit_tree records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
    /// A date in any form git accepts (such as `1700000000 +0000`); None records the current time.
    pub date: Option<String>,
}
