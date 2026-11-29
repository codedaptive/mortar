use super::run_with_input;
use gitio::Git;

/// Raw git observations/fixture setup, independent of snapshot's decisions; panics with git's stderr on failure.
pub fn run(git: &Git, args: &[&str]) -> Vec<u8> {
    let output = run_with_input(git, args, b"");
    assert!(output.status.success(), "git {args:?} in {:?}: {}: {}", git.repo, output.status, String::from_utf8_lossy(&output.stderr));
    output.stdout
}
