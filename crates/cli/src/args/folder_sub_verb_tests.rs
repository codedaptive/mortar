use super::{folder_sub_verb, FolderSub};

fn sub(words: &[&str]) -> Result<FolderSub, String> {
    folder_sub_verb(&words.iter().map(|word| word.to_string()).collect::<Vec<_>>())
}

#[test]
fn reads_the_first_word_only_and_refuses_a_missing_or_unknown_one() {
    assert_eq!(sub(&["drop", "extra"]), Ok(FolderSub::Drop));
    assert_eq!(
        sub(&[]),
        Err("folder needs a sub-verb: zone, request, remove, refresh, attempts, keep or drop".to_string())
    );
    assert_eq!(sub(&["move", "/w/a"]), Err("unknown folder sub-verb \"move\"".to_string()));
}

#[test]
fn each_sub_verb_word_names_its_own_variant() {
    for (word, sub) in [
        ("zone", FolderSub::Zone),
        ("request", FolderSub::Request),
        ("remove", FolderSub::Remove),
        ("refresh", FolderSub::Refresh),
        ("attempts", FolderSub::Attempts),
        ("keep", FolderSub::Keep),
        ("drop", FolderSub::Drop),
    ] {
        assert_eq!(folder_sub_verb(&[word.to_string()]), Ok(sub), "{word}");
    }
}
