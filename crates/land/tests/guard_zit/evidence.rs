//! read_guard_evidence in a throwaway repository: a base commit and a child, made with plain git, and an `approval`
//! record on the child made with record_evidence. Each row is one hook run; the expected answers come from
//! read_guard_evidence's contract.

use crate::fixture::refs;
use crate::plain_git::{commit, set_identity, tree};
use gitio::{Git, Oid};
use land::{read_guard_evidence, record_evidence, GuardHook, OriginEvidence};
use testkit::TestRepo;

const Z: &str = "0000000000000000000000000000000000000000";
/// An object ID no object in the repository has.
const UNKNOWN: &str = "dddddddddddddddddddddddddddddddddddddddd";

fn tx(state: &str) -> GuardHook {
    GuardHook::ReferenceTransaction { state: state.into() }
}

fn entry(old: Option<&Oid>, new: &Oid, backward: bool, names: &[&str]) -> OriginEvidence {
    OriginEvidence {
        old: old.cloned(),
        new: new.clone(),
        backward,
        names: names.iter().map(|n| n.to_string()).collect(),
    }
}

#[test]
fn read_guard_evidence_cases() {
    let repo = TestRepo::new().unwrap();
    let git = Git::new(&repo.path);
    set_identity(&repo.path);
    let base = commit(&git, &tree(&git, &[("a.txt", "base\n")]), &[], "base\n");
    let child = commit(&git, &tree(&git, &[("a.txt", "child\n")]), std::slice::from_ref(&base), "child\n");
    record_evidence(&git, "approval", &child, "zit@host", "", None).unwrap();
    let unknown = Oid::parse(UNKNOWN).unwrap();
    let push = GuardHook::PrePush { remote: "origin".into(), url: "/elsewhere".into(), push_urls: Some(vec![]) };

    let rows: Vec<(&str, GuardHook, String, Vec<OriginEvidence>)> = vec![
        (
            "forward",
            tx("prepared"),
            format!("{base} {child} refs/heads/main\n"),
            vec![entry(Some(&base), &child, false, &["approval"])],
        ),
        (
            "backward",
            tx("prepared"),
            format!("{child} {base} refs/heads/main\n"),
            vec![entry(Some(&child), &base, true, &[])],
        ),
        (
            "creation",
            tx("prepared"),
            format!("{Z} {child} refs/heads/main\n"),
            vec![entry(None, &child, false, &["approval"])],
        ),
        (
            "push, remote oid unknown here",
            push,
            format!("refs/heads/main {child} refs/heads/main {UNKNOWN}\n"),
            vec![entry(Some(&unknown), &child, false, &["approval"])],
        ),
        ("not origin", tx("prepared"), format!("{base} {child} refs/heads/feature\n"), vec![]),
        ("committed", tx("committed"), format!("{base} {child} refs/heads/main\n"), vec![]),
    ];
    let mut failures = Vec::new();
    for (name, hook, input, want) in rows {
        match read_guard_evidence(&git, &hook, &input, &refs()) {
            Ok(got) if got == want => {}
            got => failures.push(format!("{name}: got {got:?}, want {want:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
