use super::floor_command;
use crate::args::parse_args;

#[test]
fn names_the_sub_verb_for_folder_and_guard_and_the_verb_alone_otherwise() {
    for (line, command) in [
        (&["guard", "install", "--actor", "ops"][..], "guard install"),
        (&["--json", "guard", "status"][..], "guard status"),
        (&["folder", "request", "core", "task", "/tmp/f", "--paths", "src"][..], "folder request"),
        (&["folder", "drop", "extra"][..], "folder drop"),
        (&["join", "--json"][..], "join"),
        (&["squash", "core", "--actor", "ops"][..], "squash"),
    ] {
        let argv: Vec<String> = line.iter().map(|word| word.to_string()).collect();
        assert_eq!(floor_command(&parse_args(&argv).unwrap()), command, "{line:?}");
    }
}
