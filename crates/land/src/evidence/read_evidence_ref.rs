//! read_evidence_ref: one evidence ref read as a record, or as unreadable with why. No unit test: it reads objects
//! with git; decode_evidence_record_tests covers the record's text. tests/evidence_zit (recording.rs) covers it
//! through evidence_for: a record read back, and a record whose evidence.json is garbage listed as unreadable.

use crate::evidence::{decode_evidence_record, evidence_prefix, EvidenceEntry, EvidenceRecord};
use gitio::{Git, Oid};
use std::path::Path;

/// The ref `refname` under `commit`'s prefix, pointing at `record_commit`, read as a record: the record commit's
/// `tree` line, that tree's `evidence.json`, its text decoded, each object read with its own object_bytes call. It is
/// a Record only when the record's commit is `commit`, its tree is `tree` (`commit`'s tree; None: `commit` names no
/// commit) and its name is the ref's last part; every failure, of git or of the record, is Unreadable with why.
pub(crate) fn read_evidence_ref(
    git: &Git,
    refname: &str,
    record_commit: &Oid,
    commit: &Oid,
    tree: Option<&Oid>,
) -> EvidenceEntry {
    let name = refname.strip_prefix(&evidence_prefix(commit)).unwrap_or(refname).to_string();
    match read_record(git, record_commit).and_then(|record| bound(record, &name, commit, tree)) {
        Ok(record) => EvidenceEntry::Record(record),
        Err(why) => EvidenceEntry::Unreadable { name, refname: refname.to_string(), why },
    }
}

/// The record evidence.json holds in the tree of `record_commit`.
fn read_record(git: &Git, record_commit: &Oid) -> Result<EvidenceRecord, String> {
    let commit_bytes = one_object(git, record_commit, "record commit")?;
    let tree = commit_bytes
        .split(|b| *b == b'\n')
        .next()
        .and_then(|line| line.strip_prefix(b"tree "))
        .and_then(|hex| std::str::from_utf8(hex).ok())
        .and_then(|hex| Oid::parse(hex).ok())
        .ok_or_else(|| format!("the record commit {record_commit} has no tree line"))?;
    let blob = git
        .tree_entry(&tree, Path::new("evidence.json"))
        .map_err(|error| format!("the record tree {tree} cannot be read: {error}"))?
        .ok_or_else(|| format!("the record tree {tree} holds no evidence.json"))?;
    let text = String::from_utf8(one_object(git, &blob, "evidence.json")?)
        .map_err(|_| format!("evidence.json {blob} is not UTF-8"))?;
    decode_evidence_record(&text)
}

/// The bytes of the object `id`, read with their own object_bytes call; `what` names it in the refusal.
fn one_object(git: &Git, id: &Oid, what: &str) -> Result<Vec<u8>, String> {
    git.object_bytes(std::slice::from_ref(id))
        .map_err(|error| format!("the {what} {id} cannot be read: {error}"))?
        .pop()
        .ok_or_else(|| format!("git answered nothing for the {what} {id}"))
}

/// `record` when it is bound to `commit`, its `tree` and the ref's `name`; else why not.
fn bound(record: EvidenceRecord, name: &str, commit: &Oid, tree: Option<&Oid>) -> Result<EvidenceRecord, String> {
    let Some(tree) = tree else {
        return Err(format!("{commit} names no commit in this repository"));
    };
    if record.name != name {
        return Err(format!("the record is named {:?}, not {name:?}", record.name));
    }
    if record.commit != *commit {
        return Err(format!("the record is for commit {}, not {commit}", record.commit));
    }
    if record.tree != *tree {
        return Err(format!("the record names tree {}, but {commit}'s tree is {tree}", record.tree));
    }
    Ok(record)
}
