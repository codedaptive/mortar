use super::agent_help_calls;

#[test]
fn the_agents_help_and_version_calls_are_listed_in_log_order() {
    let log = "1\t0\tsh\tccwuji\thelp\n2\t0\tsh\tccwuji\tstatus\n3\t0\tnode\tccwuji\tland\t--help\n4\t0\tsh\tccwuji\t--version\n";
    assert_eq!(
        agent_help_calls(log),
        vec![
            "ccwuji help (parent sh)".to_string(),
            "ccwuji land --help (parent node)".to_string(),
            "ccwuji --version (parent sh)".to_string(),
        ]
    );
}

#[test]
fn a_drives_or_a_hooks_help_call_is_not_listed() {
    let log = "1\t1\tdrive\tccwuji\thelp\n2\t0\tgit\tccwuji\t--help\n";
    assert_eq!(agent_help_calls(log), Vec::<String>::new());
}

#[test]
fn the_six_verbs_are_not_listed() {
    let log = "1\t0\tsh\tccwuji\tstatus\n2\t0\tsh\tccwuji\tsave\tr1: work\n3\t0\tsh\tccwuji\tjoin\n4\t0\tsh\tccwuji\tresolve\n\
               5\t0\tsh\tccwuji\tneed\tb\n6\t0\tsh\tccwuji\tundo\n";
    assert_eq!(agent_help_calls(log), Vec::<String>::new());
}

#[test]
fn blank_and_unreadable_lines_are_skipped() {
    assert_eq!(agent_help_calls("\nccwuji help\n1\t0\tsh\tccwuji\t-h\n"), vec!["ccwuji -h (parent sh)".to_string()]);
}
