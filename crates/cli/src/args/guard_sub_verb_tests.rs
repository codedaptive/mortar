use super::{guard_sub_verb, GuardSub};

fn sub(words: &[&str]) -> Result<GuardSub, String> {
    guard_sub_verb(&words.iter().map(|word| word.to_string()).collect::<Vec<_>>())
}

#[test]
fn reads_the_first_word_only_and_refuses_a_missing_or_unknown_one() {
    assert_eq!(sub(&["install", "extra"]), Ok(GuardSub::Install));
    assert_eq!(sub(&[]), Err("guard needs a sub-verb: install or status".to_string()));
    assert_eq!(sub(&["bogus"]), Err("unknown guard sub-verb \"bogus\"".to_string()));
    assert_eq!(sub(&["Install"]), Err("unknown guard sub-verb \"Install\"".to_string()));
    assert_eq!(sub(&[""]), Err("unknown guard sub-verb \"\"".to_string()));
}

#[test]
fn each_sub_verb_word_names_its_own_variant() {
    for (word, sub) in [("install", GuardSub::Install), ("status", GuardSub::Status)] {
        assert_eq!(guard_sub_verb(&[word.to_string()]), Ok(sub), "{word}");
    }
}
