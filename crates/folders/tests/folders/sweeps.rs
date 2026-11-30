//! sweep_refs joins real branch containment/worktree discovery, oplog and maintenance. Each sweep runs in a test
//! child (the `*_shimmed_child` tests) with instrument's git shim first on its PATH; the parent checks the state after.
use super::maintenance_support::*;
use crate::support::{assert_child_passed, run};
use folders::FolderError;
use gitio::Oid;
use oplog::ProtectedRef;
use std::fs;
use std::path::Path;

/// In a child: sweep_refs under the caller's lock, no zones, the extra refs the parent set in MORTAR_TEST_EXTRA.
fn sweep_in_child(protected: &[ProtectedRef]) -> Result<Vec<String>, FolderError> {
    let (git, common) = worker_git();
    let extra = words("MORTAR_TEST_EXTRA");
    caller(&git, &common, || folders::sweep_refs(&git, ACTOR, &[], &extra, protected))
}
fn words(name: &str) -> Vec<String> { given(name).split_whitespace().map(str::to_string).collect() }
/// How many git calls in instrument's verbs log had `verb` as their verb.
fn calls(verbs: &Path, verb: &str) -> usize { fs::read_to_string(verbs).unwrap().lines().filter(|line| *line == verb).count() }

#[test]
fn sweep_deletes_closed_snapshot_joined_leftover_and_extra_but_keeps_open_unjoined_and_checked_out() {
    let m = Removal::new(); m.snapshot();
    let pending = child(&m.f, "unjoined work");
    for (name, id) in [
        ("refs/heads/req/red/left", &m.f.head), ("refs/mortar/snap/red/left", &m.f.head),
        ("refs/heads/req/red/pending", &pending), ("refs/mortar/snap/red/pending", &pending),
        ("refs/mortar/snap/red/closed", &m.f.head), ("refs/checkpoints/closed", &m.f.head),
    ] { run(&m.f.git, &["update-ref", name, id.as_str()]); }
    let mut expected = refs(&m.f.git);
    let deleted = ["refs/mortar/snap/red/closed", "refs/heads/req/red/left", "refs/mortar/snap/red/left", "refs/checkpoints/closed"];
    for name in deleted { expected.remove(name); }
    let start = records(&m.f).len();
    let (mut child, _, verbs) = instrument(&m.f, "observe", "", &m.f.head, "sweeps::sweep_deletes_shimmed_child");
    child.env("MORTAR_TEST_EXTRA", "refs/checkpoints/closed refs/checkpoints/absent refs/checkpoints/closed").env("MORTAR_TEST_DELETED", deleted.join(" "));
    assert_child_passed(&child.output().unwrap());
    assert_eq!(refs(&m.f.git), expected);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()), "joined but checked-out request is kept");
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref("refs/heads/req/red/pending").unwrap(), Some(pending));
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"zone\n");
    let ops = records(&m.f); assert_delete_pair(&ops[start..], "folder-sweep-refs", &deleted, &m.f.head);
    assert_eq!(calls(&verbs, "maintenance"), 1);
    let before_log = log(&m.f);
    child.env("MORTAR_TEST_EXTRA", "refs/checkpoints/absent").env("MORTAR_TEST_DELETED", "");
    assert_child_passed(&child.output().unwrap());
    assert_eq!(log(&m.f), before_log, "empty selection logs no op");
    assert_eq!(calls(&verbs, "maintenance"), 2, "maintenance still runs with no refs to sweep");
    assert_eq!(refs(&m.f.git), expected);
}

#[test]
#[ignore = "runs only as the shimmed child of sweep_deletes_closed_snapshot_joined_leftover_and_extra_but_keeps_open_unjoined_and_checked_out"]
fn sweep_deletes_shimmed_child() {
    assert_eq!(sweep_in_child(&[]).unwrap(), words("MORTAR_TEST_DELETED"));
}

#[test]
fn forbidden_namespace_and_caller_protected_extras_refuse_before_any_op_or_deletion_even_when_absent() {
    for name in ["refs/heads/keep", "refs/mortar/keep", "refs/remotes/origin/keep", "refs/checkpoints/protected"] {
        for present in [false, true] {
            let m = Removal::new();
            for candidate in ["refs/mortar/snap/red/closed", "refs/checkpoints/allowed"] {
                run(&m.f.git, &["update-ref", candidate, m.f.head.as_str()]);
            }
            if present { run(&m.f.git, &["update-ref", name, m.f.head.as_str()]); }
            let before_refs = refs(&m.f.git); let before_log = log(&m.f);
            let (mut child, _, verbs) = instrument(&m.f, "observe", "", &m.f.head, "sweeps::sweep_refused_shimmed_child");
            let output = child.env("MORTAR_TEST_EXTRA", format!("refs/checkpoints/allowed {name}")).env("MORTAR_TEST_REFUSED", name).output().unwrap();
            assert_child_passed(&output);
            assert_eq!(refs(&m.f.git), before_refs, "present={present} {name}");
            assert_eq!(log(&m.f), before_log);
            assert!(calls(&verbs, "for-each-ref") > 0 && calls(&verbs, "worktree") > 0, "the sweep read refs and worktrees");
            assert_eq!(calls(&verbs, "maintenance"), 0, "refusal must precede maintenance too");
        }
    }
}

#[test]
#[ignore = "runs only as the shimmed child of forbidden_namespace_and_caller_protected_extras_refuse_before_any_op_or_deletion_even_when_absent"]
fn sweep_refused_shimmed_child() {
    let name = given("MORTAR_TEST_REFUSED");
    let protected = [ProtectedRef { refname: "refs/checkpoints/protected".into(), by: "fixture-owner".into() }];
    match sweep_in_child(&protected).unwrap_err() {
        FolderError::ExtraRefRefused { refname, reason } => {
            assert_eq!(refname, name);
            if name == "refs/checkpoints/protected" { assert_eq!(reason, "is protected by fixture-owner"); }
            else { assert!(reason.starts_with("is under refs/"), "{reason}"); }
        }
        other => panic!("expected ExtraRefRefused: {other:?}"),
    }
}

#[test]
fn sweep_cas_race_names_changed_ref_and_deletes_none_of_the_other_selected_refs() {
    let m = Removal::new();
    let closed = "refs/mortar/snap/red/closed";
    let extra = "refs/checkpoints/closed";
    for name in [closed, extra] { run(&m.f.git, &["update-ref", name, m.f.head.as_str()]); }
    let next = child(&m.f, "concurrent extra ref");
    let mut expected = refs(&m.f.git); expected.insert(extra.into(), next.to_string());
    let (mut child, marker, verbs) = instrument(&m.f, "sweep-race", extra, &next, "sweeps::sweep_race_shimmed_child");
    assert_child_passed(&child.env("MORTAR_TEST_EXTRA", extra).output().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"raced\n");
    assert_eq!(refs(&m.f.git), expected, "transaction must not delete the closed snapshot either");
    assert_eq!(calls(&verbs, "maintenance"), 0);
    assert!(matches!(&records(&m.f).last().unwrap().result, Some(oplog::OpResult::Stale { refname, actual: Some(_) }) if refname == extra));
}

#[test]
#[ignore = "runs only as the shimmed child of sweep_cas_race_names_changed_ref_and_deletes_none_of_the_other_selected_refs"]
fn sweep_race_shimmed_child() {
    let (extra, next) = (given("MORTAR_TEST_REF"), Oid::parse(&given("MORTAR_TEST_NEW")).unwrap());
    assert!(matches!(sweep_in_child(&[]).unwrap_err(), FolderError::RefMoved { refname, at } if refname == extra && at == Some(next)));
}
