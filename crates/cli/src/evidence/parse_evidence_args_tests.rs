//! parse_evidence_args: each sub-verb's words read, a change ID told from any other commit word, and each word it
//! refuses.

use oplog::ChangeId;

use super::{parse_evidence_args, EvidenceAddWords, EvidenceTarget, EvidenceWords};

const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";
const SHA1: &str = "abcdef0123456789abcdef0123456789abcdef01";

fn rev(word: &str) -> EvidenceTarget {
    EvidenceTarget::Rev(word.to_string())
}

fn add(name: &str, target: EvidenceTarget, detail: Option<&str>, file: Option<&str>) -> EvidenceWords {
    EvidenceWords::Add(EvidenceAddWords {
        name: name.to_string(),
        target,
        detail: detail.map(str::to_string),
        file: file.map(str::to_string),
    })
}

#[test]
fn parse_evidence_args_reads_each_form_and_refuses_each_bad_line() {
    let change = EvidenceTarget::Change(ChangeId::parse(CHANGE).unwrap());
    let rows: Vec<(Vec<&str>, Result<EvidenceWords, &str>)> = vec![
        (vec!["add", "approval", CHANGE], Ok(add("approval", change.clone(), None, None))),
        (vec!["add", "tests-passed", SHA1], Ok(add("tests-passed", rev(SHA1), None, None))),
        (vec!["add", "approval", "HEAD~1"], Ok(add("approval", rev("HEAD~1"), None, None))),
        (
            vec!["add", "--detail", "all green", "ccjin-proven", "HEAD", "--file", "out/receipt.txt"],
            Ok(add("ccjin-proven", rev("HEAD"), Some("all green"), Some("out/receipt.txt"))),
        ),
        (vec!["add", "approval", "HEAD", "--detail", ""], Ok(add("approval", rev("HEAD"), Some(""), None))),
        (vec!["list", CHANGE], Ok(EvidenceWords::List(change))),
        (vec!["list", "main"], Ok(EvidenceWords::List(rev("main")))),
        (vec![], Err("evidence needs a sub-verb: add or list")),
        (vec!["show", "HEAD"], Err("unknown evidence sub-verb \"show\"")),
        (vec!["add"], Err("evidence add needs a name and a commit or change ID")),
        (vec!["add", "approval"], Err("evidence add needs a commit or change ID after the name")),
        (vec!["add", "approval", "HEAD", "extra"], Err("unexpected word \"extra\" after the commit")),
        (vec!["add", "approval", "HEAD", "--detail"], Err("--detail needs a value")),
        (vec!["add", "approval", "HEAD", "--file"], Err("--file needs a value")),
        (vec!["add", "approval", "HEAD", "--detail", "a", "--detail", "b"], Err("--detail is given twice")),
        (vec!["add", "approval", "HEAD", "--file", "a", "--file", "b"], Err("--file is given twice")),
        (vec!["add", "approval", "HEAD", "--file", ""], Err("--file needs a path")),
        (vec!["add", "approval", "HEAD", "--force"], Err("unknown option \"--force\" in evidence add")),
        (vec!["list"], Err("evidence list needs a commit or change ID")),
        (vec!["list", "HEAD", "main"], Err("unexpected word \"main\" after the commit")),
        (vec!["list", "HEAD", "--detail", "x"], Err("unexpected word \"--detail\" after the commit")),
    ];
    for (words, expected) in rows {
        let rest: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        assert_eq!(parse_evidence_args(&rest), expected.map_err(str::to_string), "{words:?}");
    }
}
