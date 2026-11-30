//! parse_guard_args: install and status alone, and each word it refuses.

use super::parse_guard_args;
use crate::args::GuardSub;

fn parse(words: &[&str]) -> Result<GuardSub, String> {
    parse_guard_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

#[test]
fn install_and_status_take_no_words() {
    assert_eq!(parse(&["install"]), Ok(GuardSub::Install));
    assert_eq!(parse(&["status"]), Ok(GuardSub::Status));
}

#[test]
fn a_word_after_the_sub_verb_is_refused_by_name() {
    assert_eq!(parse(&["install", "now"]), Err("unexpected word \"now\" in guard install".to_string()));
    assert_eq!(parse(&["status", "--all", "x"]), Err("unexpected word \"--all\" in guard status".to_string()));
}
