use super::{evidence_sub_verb, EvidenceSub};

#[test]
fn evidence_sub_verb_reads_the_first_word_only() {
    let rows: [(&[&str], Result<EvidenceSub, &str>); 6] = [
        (&["add", "approval", "HEAD"], Ok(EvidenceSub::Add)),
        (&["list", "HEAD"], Ok(EvidenceSub::List)),
        (&[], Err("evidence needs a sub-verb: add or list")),
        (&["remove"], Err("unknown evidence sub-verb \"remove\"")),
        (&["Add"], Err("unknown evidence sub-verb \"Add\"")),
        (&[""], Err("unknown evidence sub-verb \"\"")),
    ];
    for (words, expected) in rows {
        let rest: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        assert_eq!(evidence_sub_verb(&rest), expected.map_err(str::to_string), "{words:?}");
    }
}
