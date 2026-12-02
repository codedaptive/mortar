//! split_usage_forms: one line per top-level alternative of the first "( a | b )" group, with the text before and
//! after it and single spaces; a bar inside brackets or a nested group does not split; no group is one line.
//! Unit test: split_usage_forms is pure; every input is a literal.

use super::split_usage_forms;

#[test]
fn a_bar_inside_brackets_is_not_split() {
    assert_eq!(split_usage_forms("ccwuji x (a [b | c] | d) [--json]"), vec!["ccwuji x a [b | c] [--json]", "ccwuji x d [--json]"]);
}

#[test]
fn a_nested_group_is_not_split() {
    assert_eq!(split_usage_forms("ccwuji x (a (b | c) | d)"), vec!["ccwuji x a (b | c)", "ccwuji x d"]);
}

#[test]
fn a_usage_with_no_group_is_one_line_unchanged() {
    assert_eq!(split_usage_forms("ccwuji x [--y a|b] [--json]"), vec!["ccwuji x [--y a|b] [--json]"]);
}

#[test]
fn nothing_after_the_group_adds_no_space() {
    assert_eq!(split_usage_forms("ccwuji x (a | b)"), vec!["ccwuji x a", "ccwuji x b"]);
}
