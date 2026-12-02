//! read_once_flag: each of the six once-valued flags is read into the once map with the next word, a second one or a
//! missing value is refused, and any other flag is left unread.
//! Unit test: read_once_flag and init_flag_value are pure.

use std::collections::BTreeMap;

use super::read_once_flag;

/// The answer, the once map and the words left unread.
type Outcome = (Result<bool, String>, Vec<(String, String)>, Vec<String>);

/// The outcome for `flag` followed by `rest`, with `once` already holding what was read before.
fn read(flag: &str, rest: &[&str], mut once: BTreeMap<String, String>) -> Outcome {
    let rest = strings(rest);
    let mut words = rest.iter();
    let answer = read_once_flag(flag, &mut words, &mut once);
    (answer, once.into_iter().collect(), words.cloned().collect())
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn each_once_flag_is_read_once_and_others_are_not() {
    let flags = ["--origin", "--integration", "--remote", "--cap-bytes", "--floor-bytes", "--formatter-timeout"];
    for flag in flags {
        let pair = vec![(flag.to_string(), "v1".to_string())];
        let first = read(flag, &["v1", "next"], BTreeMap::new());
        assert_eq!(first, (Ok(true), pair.clone(), strings(&["next"])), "{flag}");
        let twice = read(flag, &["v2"], pair.iter().cloned().collect());
        assert_eq!(twice.0, Err(format!("{flag} is given twice")), "{flag} twice");
        let missing = read(flag, &[], BTreeMap::new());
        assert_eq!(missing, (Err(format!("{flag} needs a value")), vec![], vec![]), "{flag} missing");
    }
    assert_eq!(read("--zone", &["a"], BTreeMap::new()), (Ok(false), vec![], strings(&["a"])));
}
