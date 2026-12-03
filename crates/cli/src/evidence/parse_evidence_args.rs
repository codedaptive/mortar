//! The words of `ccwuji evidence` after its globals, read into the sub-verb and what it names.

use oplog::ChangeId;

use super::{EvidenceAddWords, EvidenceTarget, EvidenceWords};
use crate::args::{evidence_sub_verb, EvidenceSub};

/// The first word is the sub-verb (evidence_sub_verb). `add` takes the name, then the commit, with `--detail <text>`
/// and `--file <path>` anywhere after the sub-verb, once each; `list` takes the commit and nothing else. A commit word
/// that reads as a change ID is Change, any other word Rev. The Err is the reason: evidence_sub_verb's; a flag with no
/// value, or given twice; an empty `--file` path; an unknown `--` word (named); a word after the commit (named); or a
/// missing name or commit.
pub fn parse_evidence_args(rest: &[String]) -> Result<EvidenceWords, String> {
    let words = rest.get(1..).unwrap_or_default();
    match evidence_sub_verb(rest)? {
        EvidenceSub::Add => add_words(words).map(EvidenceWords::Add),
        EvidenceSub::List => match words {
            [] => Err("evidence list needs a commit or change ID".to_string()),
            [target] => Ok(EvidenceWords::List(target_of(target))),
            [_, extra, ..] => Err(format!("unexpected word {extra:?} after the commit")),
        },
    }
}

fn add_words(words: &[String]) -> Result<EvidenceAddWords, String> {
    let (mut detail, mut file, mut positional) = (None, None, Vec::new());
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--detail" => take(&mut detail, "--detail", words.next())?,
            "--file" => take(&mut file, "--file", words.next())?,
            _ if word.starts_with("--") => return Err(format!("unknown option {word:?} in evidence add")),
            _ if positional.len() == 2 => return Err(format!("unexpected word {word:?} after the commit")),
            _ => positional.push(word),
        }
    }
    if file.as_deref() == Some("") {
        return Err("--file needs a path".to_string());
    }
    match positional[..] {
        [name, target] => Ok(EvidenceAddWords { name: name.clone(), target: target_of(target), detail, file }),
        [_] => Err("evidence add needs a commit or change ID after the name".to_string()),
        _ => Err("evidence add needs a name and a commit or change ID".to_string()),
    }
}

/// Stores `value` as `flag`'s value; the reason when it is missing or the flag's second.
fn take(slot: &mut Option<String>, flag: &str, value: Option<&String>) -> Result<(), String> {
    match value {
        None => Err(format!("{flag} needs a value")),
        Some(_) if slot.is_some() => Err(format!("{flag} is given twice")),
        Some(value) => {
            *slot = Some(value.clone());
            Ok(())
        }
    }
}

fn target_of(word: &str) -> EvidenceTarget {
    ChangeId::parse(word).map_or_else(|_| EvidenceTarget::Rev(word.to_string()), EvidenceTarget::Change)
}
