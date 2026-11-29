use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts};

/// Seeds a ref with a plain `git update-ref`, independently of oplog::apply and gitio's ref transactions. The run
/// keeps this process's environment apart from the six git hook variables raw_git_output removes and the LC_ALL
/// and GIT_TERMINAL_PROMPT it sets, so a caller's MORTAR_OP reaches the repository's hooks.
pub fn set_ref(git: &Git, name: &str, value: &Oid) {
    raw_git(&git.repo, &["update-ref", name, value.as_str()], &RawGitOpts::default());
}
