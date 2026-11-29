use super::run_output;
use gitio::Git;

/// Runs git in the fixture's repository and returns its stdout; panics with the args, status and stderr on failure.
pub fn run(git: &Git, args: &[&str]) -> Vec<u8> {
    let output = run_output(git, args);
    assert!(
        output.status.success(),
        "git {args:?}: {}: {}", output.status, String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}
