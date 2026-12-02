use super::ccwuji_verb;

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn the_verb_is_the_first_argument_after_the_program() {
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "save", "r1: work"])), Some("save"));
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "guard-hook", "reference-transaction"])), Some("guard-hook"));
}

#[test]
fn options_before_the_verb_are_skipped() {
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "--json", "status"])), Some("status"));
}

#[test]
fn key_and_actor_and_their_values_are_skipped() {
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "--key", "k", "save"])), Some("save"));
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "--actor", "a/r1", "save"])), Some("save"));
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "--key=k", "save"])), Some("save"));
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "--actor=a/r1", "join"])), Some("join"));
}

#[test]
fn a_call_with_only_options_or_nothing_names_no_verb() {
    assert_eq!(ccwuji_verb(&argv(&["ccwuji", "--help"])), None);
    assert_eq!(ccwuji_verb(&argv(&["ccwuji"])), None);
}
