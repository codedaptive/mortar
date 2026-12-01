// A real child process that exits at once on every platform, so its pid is a dead pid once waited on.
// It reruns this test binary on an entry point no test has (Windows has no `true` program).
use std::process::{Child, Stdio};
use testkit::test_child;

pub fn exiting_child() -> Child {
    test_child("support::exiting_child::no_test_has_this_name")
        .unwrap()
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}
