use land::TestCommand;

/// check.sh run through /bin/sh, so only unix tests probe with it; the refusal cases pass it but are refused
/// before any probe.
pub fn check_script() -> TestCommand {
    TestCommand { program: "/bin/sh".into(), args: vec!["check.sh".into()] }
}
