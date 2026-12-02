//! read_rule_flag: each of the five rule flags is read into the lists or the nones, taking the next word only when
//! it has a value; any other flag is left unread.
//! Unit test: read_rule_flag and the checks it calls are pure.

use std::collections::{BTreeMap, BTreeSet};

use super::read_rule_flag;

/// The answer, the lists by flag, the nones and the words left unread.
type Outcome = (Result<bool, String>, Vec<(String, Vec<String>)>, Vec<String>, Vec<String>);

/// The outcome for `flag` followed by `rest`.
fn read(flag: &str, rest: &[&str]) -> Outcome {
    let rest = rest.iter().map(|word| (*word).to_string()).collect::<Vec<_>>();
    let mut words = rest.iter();
    let (mut lists, mut nones) = (BTreeMap::new(), BTreeSet::new());
    let answer = read_rule_flag(flag, &mut words, &mut lists, &mut nones);
    (answer, lists.into_iter().collect(), nones.into_iter().collect(), words.cloned().collect())
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn each_rule_flag_is_read_and_others_are_not() {
    let listed = |flag: &str, value: &str| vec![(flag.to_string(), strings(&[value]))];
    let rows = [
        ("--require-land", "tests", listed("--require-land", "tests"), vec![]),
        ("--require-publish", "review", listed("--require-publish", "review"), vec![]),
        ("--save-refuse", "*.key", listed("--save-refuse", "*.key"), vec![]),
        ("--require-none", "next", vec![], strings(&["--require-none"])),
        ("--save-refuse-none", "next", vec![], strings(&["--save-refuse-none"])),
    ];
    for (flag, next, lists, nones) in rows {
        let left = if nones.is_empty() { vec![] } else { strings(&[next]) };
        assert_eq!(read(flag, &[next]), (Ok(true), lists, nones, left), "{flag}");
    }
    assert_eq!(read("--zone", &["a"]), (Ok(false), vec![], vec![], strings(&["a"])));
}
