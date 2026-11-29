use crate::support::GitRepo;

/// A fresh repository; its commits take the identity testkit writes into its config, at the time they are made,
/// unless GIT_AUTHOR_*/GIT_COMMITTER_* in the environment override it.
/// A test that needs a fixed identity or date passes a Person to Git::commit_tree.
pub fn repo() -> GitRepo {
    GitRepo::new()
}
