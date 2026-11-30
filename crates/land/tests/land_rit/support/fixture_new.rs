use super::{commit, git_out, tree, Fixture, CHANGE_ID};
use gitio::Git;
use testkit::TestRepo;

impl Fixture {
    /// Commits take their identity from the repository's own config, which TestRepo::new writes.
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap(); let git = Git::new(&repo.path); let at = repo.path.as_path();
        let base_tree = tree(at, b"base\n");
        let base = commit(at, &base_tree, &[], "base\n");
        let source = commit(at, &tree(at, b"zone change\n"), std::slice::from_ref(&base),
            &format!("request change\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Request: task\nMortar-Zone: core\n"));
        // A literal known prior ID makes the trailer expectation independent of random new-ID generation.
        let prior = commit(at, &base_tree, std::slice::from_ref(&base),
            &format!("prior squash\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Zone: core\nMortar-Squash-Of: {base}\n"));
        for (name, tip) in [("refs/heads/main", &base), ("refs/heads/integration", &base),
            ("refs/heads/zone/core", &source), ("refs/mortar/squash/core", &prior)] {
            git_out(at, &["update-ref", name, tip.as_str()], None);
        }
        let common = git.common_dir().unwrap(); Self { git, common, source, _repo: repo }
    }
}
