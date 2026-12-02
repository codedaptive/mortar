use super::agent_verbs_outside_six;

#[test]
fn the_six_verbs_from_the_agent_are_not_listed() {
    let log = "1\t0\tsh\tccwuji\tstatus\n2\t0\tsh\tccwuji\tsave\tr1: work\n3\t0\tsh\tccwuji\tjoin\n\
               4\t0\tsh\tccwuji\tresolve\n5\t0\tsh\tccwuji\tneed\tb\n6\t0\tsh\tccwuji\tundo\n\
               7\t0\tsh\tccwuji\t--json\tstatus\n";
    assert_eq!(agent_verbs_outside_six(log), Vec::<String>::new());
}

#[test]
fn another_verb_from_the_agent_is_listed() {
    let log = "1\t0\tsh\tccwuji\tstatus\n2\t0\tnode\tccwuji\tland\tabc\n3\t0\tsh\tccwuji\tfolder\trequest\ta\tr9\n";
    assert_eq!(
        agent_verbs_outside_six(log),
        vec!["ccwuji land abc (parent node)".to_string(), "ccwuji folder request a r9 (parent sh)".to_string()]
    );
}

#[test]
fn hook_calls_and_the_drives_calls_are_not_the_agents() {
    let log = "1\t0\tgit\tccwuji\tguard-hook\treference-transaction\n2\t2\tdrive\tccwuji\tsave\trc: conflict\n\
               3\t2\tdrive\tccwuji\tguard-hook\tpre-push\n";
    assert_eq!(agent_verbs_outside_six(log), Vec::<String>::new());
}

#[test]
fn a_call_naming_no_verb_is_not_listed() {
    assert_eq!(agent_verbs_outside_six("1\t0\tsh\tccwuji\n2\t0\tsh\tccwuji\t--json\n"), Vec::<String>::new());
}

#[test]
fn help_and_version_calls_from_the_agent_are_not_listed() {
    let log = "1\t0\tsh\tccwuji\thelp\n2\t0\tsh\tccwuji\thelp\tland\n3\t0\tsh\tccwuji\tland\t--help\n4\t0\tsh\tccwuji\tfolder\t-h\n\
               5\t0\tsh\tccwuji\t--version\n6\t0\tsh\tccwuji\t--json\t--version\n";
    assert_eq!(agent_verbs_outside_six(log), Vec::<String>::new());
}

#[test]
fn a_version_flag_beside_a_verb_or_help_after_the_end_of_the_globals_is_listed() {
    let log = "1\t0\tsh\tccwuji\tland\n2\t0\tsh\tccwuji\tland\t--version\n3\t0\tsh\tccwuji\t--\thelp\n";
    assert_eq!(
        agent_verbs_outside_six(log),
        vec![
            "ccwuji land (parent sh)".to_string(),
            "ccwuji land --version (parent sh)".to_string(),
            "ccwuji -- help (parent sh)".to_string(),
        ]
    );
}

#[test]
fn an_unreadable_line_is_listed_and_blank_lines_are_skipped() {
    assert_eq!(agent_verbs_outside_six("\nccwuji status\n"), vec!["unreadable ccwuji.log line: ccwuji status".to_string()]);
}
