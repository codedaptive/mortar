//! usage_forms: a verb's usage one line per form of its "( a | b )" group, unchanged without one; --version's
//! line; nothing for an unknown name.
//! Unit test: args/find_verb, the verb table and split_usage_forms are pure and used directly.

use super::usage_forms;

#[test]
fn folder_has_seven_forms() {
    assert_eq!(
        usage_forms("folder"),
        vec![
            "ccwuji folder zone <zone> <path> [--start <commit>] --actor <name> [--key <operation key>] [--json]",
            "ccwuji folder request <zone> <request> <path> --paths <path>... [--with <zone>]... --actor <name> [--key \
             <operation key>] [--json]",
            "ccwuji folder remove <path> --actor <name> [--key <operation key>] [--json]",
            "ccwuji folder attempts <n> <dir> --actor <name> [--key <operation key>] [--json]",
            "ccwuji folder keep <k> --actor <name> [--key <operation key>] [--json]",
            "ccwuji folder drop --actor <name> [--key <operation key>] [--json]",
            "ccwuji folder refresh <zone folder path> --actor <name> [--key <operation key>] [--json]",
        ]
    );
}

#[test]
fn guard_has_two_forms() {
    assert_eq!(
        usage_forms("guard"),
        vec![
            "ccwuji guard install --actor <name> [--key <operation key>] [--json]",
            "ccwuji guard status --actor <name> [--key <operation key>] [--json]",
        ]
    );
}

#[test]
fn evidence_has_two_forms_with_add_keeping_its_brackets() {
    assert_eq!(
        usage_forms("evidence"),
        vec![
            "ccwuji evidence add <name> <commit or change ID> [--detail <text>] [--file <path>] --actor <name> [--key \
             <operation key>] [--json]",
            "ccwuji evidence list <commit or change ID> --actor <name> [--key <operation key>] [--json]",
        ]
    );
}

#[test]
fn guard_hook_has_two_forms_with_nothing_after() {
    assert_eq!(
        usage_forms("guard-hook"),
        vec!["ccwuji guard-hook reference-transaction <state>", "ccwuji guard-hook pre-push <remote> <url>"]
    );
}

#[test]
fn status_is_one_line() {
    assert_eq!(usage_forms("status"), vec!["ccwuji status [--json]"]);
}

#[test]
fn help_is_one_line() {
    assert_eq!(usage_forms("help"), vec!["ccwuji help [<verb>] [--json]"]);
}

#[test]
fn version_has_its_line() {
    assert_eq!(usage_forms("--version"), vec!["ccwuji --version [--json]"]);
}

#[test]
fn an_unknown_name_has_no_lines() {
    for name in ["nosuch", "", "-h"] {
        assert_eq!(usage_forms(name), Vec::<String>::new(), "{name:?}");
    }
}
