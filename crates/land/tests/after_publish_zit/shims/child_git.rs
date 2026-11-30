use gitio::Git;

/// The child's git: the fixture repository's, git found on the child's PATH.
pub(super) fn child_git() -> Git {
    Git::new(std::env::var_os("MORTAR_TEST_REPO").unwrap())
}
