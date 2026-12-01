use testkit::RawGitOpts;

/// Options for a fixture's raw git run: the system and global config are shut out, so git reads only the test
/// repository's own config.
pub fn raw_opts() -> RawGitOpts {
    RawGitOpts {
        env: vec![("GIT_CONFIG_NOSYSTEM".into(), "1".into()), ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into())],
        ..RawGitOpts::default()
    }
}
