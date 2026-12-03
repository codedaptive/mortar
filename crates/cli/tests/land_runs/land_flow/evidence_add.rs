//! `ccwuji evidence add` (SPEC-cli 06, SPEC-land 10 "An evidence record") through the binary: a record written once
//! at refs/wuji/evidence/<commit>/<name>, the same again already recorded, another detail refused, bad words refused
//! with nothing written, a change ID resolved to its squash's commit, and a file attached by its base name.
use super::fixture::Landing;
use crate::{json::Value, support::write};

fn member<'a>(object: &'a [(String, Value)], key: &str) -> &'a Value {
    &object.iter().find(|(name, _)| name == key).unwrap_or_else(|| panic!("no member {key}")).1
}

fn text(value: &str) -> Value { Value::Text(value.to_string()) }

#[test]
fn evidence_add_records_once_repeats_as_already_recorded_and_refuses_another_detail() {
    let s = Landing::without_remote(false);
    let commit = s.squash.commit.as_str();
    let refname = format!("refs/wuji/evidence/{commit}/approval");
    let add = ["add", "approval", commit, "--detail", "reviewed by hand"];
    let r = s.evidence(&add, 0, "recorded");
    assert_eq!(r.text("ref"), refname);
    let tree = s.f.git.commit_info(&s.squash.commit).unwrap().tree;
    let record = r.object("record");
    for (key, value) in [("name", text("approval")), ("commit", text(commit)), ("tree", text(tree.as_str())),
        ("actor", text("land-flow")), ("detail", text("reviewed by hand")), ("file", Value::Null)] {
        assert_eq!(member(record, key), &value, "{key}");
    }
    let held = s.f.git.read_ref(&refname).unwrap().expect("the record's ref");
    assert!(s.f.git.commit_info(&held).unwrap().parents.is_empty());
    let before = s.observe();
    assert_eq!(s.evidence(&add, 0, "already-recorded").text("ref"), refname);
    assert_eq!(s.observe(), before);
    let differs = s.evidence(&["add", "approval", commit, "--detail", "another detail"], 3, "differs");
    assert_eq!(differs.text("ref"), refname);
    assert_eq!(differs.text("owner"), "land-flow");
    assert_eq!(s.observe(), before);
}

#[test]
fn evidence_add_refuses_a_bad_name_a_two_line_detail_or_no_commit_with_nothing_written() {
    let s = Landing::without_remote(false);
    let commit = s.squash.commit.as_str();
    let long = "a".repeat(41);
    let rows: [&[&str]; 5] = [
        &["add", "Approval", commit],
        &["add", "ccjin_proven", commit],
        &["add", long.as_str(), commit],
        &["add", "approval", commit, "--detail", "two\nlines"],
        &["add", "approval", "no-such-branch"],
    ];
    let before = s.observe();
    for words in rows {
        s.evidence(words, 3, "refused");
        assert_eq!(s.observe(), before, "{words:?}");
    }
}

#[test]
fn evidence_add_by_change_id_records_for_the_squash_commit() {
    let s = Landing::without_remote(false);
    let r = s.evidence(&["add", "approval", s.squash.change_id.as_str()], 0, "recorded");
    let refname = format!("refs/wuji/evidence/{}/approval", s.squash.commit);
    assert_eq!(r.text("ref"), refname);
    assert!(s.f.git.read_ref(&refname).unwrap().is_some());
}

#[test]
fn evidence_add_attaches_a_file_by_its_base_name_and_an_unreadable_file_is_usage() {
    let s = Landing::without_remote(false);
    let commit = s.squash.commit.as_str();
    // The command runs in <root>/main, so ../proof is the throwaway root's own folder, outside the repository.
    write(&s.f.root, "proof/run.log", b"12 passed\n");
    let before = s.observe();
    s.evidence(&["add", "ccjin-proven", commit, "--file", "../proof/absent.log"], 2, "usage");
    assert_eq!(s.observe(), before);
    let r = s.evidence(&["add", "ccjin-proven", commit, "--file", "../proof/run.log"], 0, "recorded");
    let file = Value::Object(vec![("name".into(), text("run.log")), ("size".into(), Value::Number(10))]);
    assert_eq!(member(r.object("record"), "file"), &file);
    let held = s.f.git.read_ref(r.text("ref")).unwrap().expect("the record's ref");
    assert_eq!(s.f.blob(&held, "attachment"), b"12 passed\n");
}
