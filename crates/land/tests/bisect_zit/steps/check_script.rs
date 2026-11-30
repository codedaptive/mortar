use land::TestCommand;

pub fn check_script() -> TestCommand {
    TestCommand { program: "/bin/sh".into(), args: vec!["check.sh".into()] }
}
