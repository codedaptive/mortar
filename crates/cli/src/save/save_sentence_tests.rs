//! save_sentence: one non-blank, one-line argument is the sentence; no word, two words, a blank or a multi-line one
//! is refused with why. Each --path <p> or --path=<p>, anywhere and repeated, is a named path in order; one with no
//! value, an empty value or a dashed one is save's usage error, exit 2.
//! Unit tests: the one-argument cases run snapshot::sentence_refusal, exported and pure on the text; the
//! report module is pure and used directly.

use std::path::PathBuf;

use super::save_sentence;
use crate::report::{ExitCode, Report};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

fn refused(why: &str) -> Report {
    Report {
        verb: "save".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![why.to_string(), "nothing ran".to_string()],
        owner: None,
        next: "ccwuji save \"<one line saying what changed>\"".to_string(),
        fields: Vec::new(),
    }
}

const NOT_ONE: &str = "save takes one sentence, quoted as one argument";
const EMPTY: &str = "the sentence is empty or only whitespace";
const BREAK: &str = "the sentence holds a line break; a commit subject is one line";

#[test]
fn no_word_is_refused() {
    assert_eq!(save_sentence(&[], false), Err(refused(NOT_ONE)));
}

#[test]
fn two_words_are_refused() {
    assert_eq!(save_sentence(&words(&["fix", "parser"]), false), Err(refused(NOT_ONE)));
}

#[test]
fn one_sentence_is_the_word() {
    assert_eq!(save_sentence(&words(&["fix the parser"]), false), Ok(("fix the parser", Vec::new())));
}

#[test]
fn an_empty_sentence_is_refused() {
    assert_eq!(save_sentence(&words(&[""]), false), Err(refused(EMPTY)));
}

#[test]
fn a_whitespace_sentence_is_refused() {
    assert_eq!(save_sentence(&words(&["   "]), false), Err(refused(EMPTY)));
}

#[test]
fn a_newline_is_refused() {
    assert_eq!(save_sentence(&words(&["a\nb"]), false), Err(refused(BREAK)));
}

#[test]
fn a_carriage_return_is_refused() {
    assert_eq!(save_sentence(&words(&["a\rb"]), false), Err(refused(BREAK)));
}

#[test]
fn each_path_flag_names_a_path_in_order() {
    let rows: [(&[&str], &str, &[&str]); 4] = [
        (&["fix", "--path", "src/.env"], "fix", &["src/.env"]),
        (&["--path=elsewhere", "fix"], "fix", &["elsewhere"]),
        (&["--path", "a", "fix", "--path=b/c", "--path", "d"], "fix", &["a", "b/c", "d"]),
        (&["fix the parser"], "fix the parser", &[]),
    ];
    for (line, sentence, named) in rows {
        let named: Vec<PathBuf> = named.iter().map(PathBuf::from).collect();
        assert_eq!(save_sentence(&words(line), false), Ok((sentence, named)), "{line:?}");
    }
}

#[test]
fn a_path_flag_without_a_path_is_saves_usage() {
    let rows: [(&[&str], bool, &str); 5] = [
        (&["fix", "--path"], false, "--path needs a path"),
        (&["fix", "--path="], true, "--path needs a path"),
        (&["fix", "--path", ""], false, "--path needs a path"),
        (&["--path", "-x", "fix"], false, "--path needs a path, not \"-x\""),
        (&["fix", "--path=--json"], false, "--path needs a path, not \"--json\""),
    ];
    for (line, json, reason) in rows {
        let report = save_sentence(&words(line), json).unwrap_err();
        assert_eq!(
            (report.verb.as_str(), report.exit, report.outcome.as_str(), report.lines[0].as_str()),
            ("save", ExitCode::Usage, "usage", reason),
            "{line:?}"
        );
    }
}

#[test]
fn a_path_flag_leaves_the_sentence_rule_in_force() {
    assert_eq!(save_sentence(&words(&["--path", "src"]), false), Err(refused(NOT_ONE)));
    assert_eq!(save_sentence(&words(&["fix", "parser", "--path", "src"]), false), Err(refused(NOT_ONE)));
    assert_eq!(save_sentence(&words(&["  ", "--path=src"]), false), Err(refused(EMPTY)));
}
