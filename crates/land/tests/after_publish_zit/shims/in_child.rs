use crate::fixture::Fixture;
use std::path::Path;
use testkit::{path_with_first, test_child};

/// Runs the ignored test `entry` in a child with `folder` first on its PATH, the fixture repository and an outcome
/// file in `folder` named to it, plus `env`; checked to succeed; what it wrote to the outcome file.
pub(super) fn in_child(fx: &Fixture, folder: &Path, entry: &str, env: &[(&str, String)]) -> String {
    let outcome = folder.join("outcome");
    let output = test_child(entry)
        .unwrap()
        .env("PATH", path_with_first(folder))
        .env("MORTAR_TEST_REPO", &fx.git.repo)
        .env("MORTAR_TEST_OUTCOME", &outcome)
        .envs(env.iter().map(|(name, value)| (name, value)))
        .output()
        .unwrap();
    let (stdout, stderr) = (String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "child {entry}: {}\nstdout:\n{stdout}\nstderr:\n{stderr}", output.status);
    let answer = std::fs::read_to_string(&outcome).unwrap();
    std::fs::remove_file(&outcome).unwrap();
    answer
}
