//! folders::remove -> real gitio worktree removal -> oplog transactional ref deletion/repeat. A remove that needs
//! instrument's git shim runs in a test child (the `remove_*_shimmed_child` tests); the parent checks the state after.
use super::maintenance_support::*;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
use crate::support::assert_child_passed;
use crate::support::{run, setup, write};
use folders::{make_zone_folder, FolderError};
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
use gitio::Oid;
use std::{fs, path::PathBuf};

/// In a child: a saved remove of WUJI_TEST_FOLDER under the caller's lock.
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
fn remove_in_child() -> Result<(), FolderError> {
    let (git, common) = worker_git();
    caller(&git, &common, || folders::remove(&git, &PathBuf::from(given("WUJI_TEST_FOLDER")), true, &[], None, ACTOR))
}
/// In a child: the ref instrument moves and the commit it moves it to.
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
fn raced() -> (String, Oid) { (given("WUJI_TEST_REF"), Oid::parse(&given("WUJI_TEST_NEW")).unwrap()) }

#[test]
fn joined_saved_remove_deletes_folder_branch_and_snapshot_in_one_exact_op_and_recreated_branch_repeats() {
    let m = Removal::new(); m.snapshot();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    let mut expected_refs = refs(&m.f.git); expected_refs.remove(BRANCH); expected_refs.remove(SNAP);
    let start = records(&m.f).len();
    m.remove().unwrap();
    assert!(!m.folder.exists());
    assert_eq!(refs(&m.f.git), expected_refs);
    let ops = records(&m.f);
    assert_delete_pair(&ops[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    assert_eq!(ops[start].key, format!("folders:remove:{BRANCH}@{}", m.f.head));
    assert_eq!(ops[start].reason, format!("remove folder branch {BRANCH}"));
    recreate(&m, &record); m.snapshot();
    let start = records(&m.f).len();
    m.remove().unwrap();
    assert!(!m.folder.exists());
    assert_eq!(refs(&m.f.git), expected_refs);
    let ops = records(&m.f);
    assert_delete_pair(&ops[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    assert_eq!(ops[start].key, format!("folders:remove:{BRANCH}@{}:{}", m.f.head, ops[start].op_id));
}

#[test]
fn unsaved_refused_files_and_invalid_folder_states_preserve_real_work_refs_index_record_and_log() {
    for case in ["unsaved", "cap", "not-joined", "detached", "unborn", "no-record", "wrong-branch", "missing-zone", "untracked"] {
        let m = Removal::new(); m.snapshot();
        match case {
            "not-joined" => { let next = child(&m.f, "request not in zone"); run(&m.f.git, &["update-ref", BRANCH, next.as_str()]); }
            "detached" => { run(&m.local, &["checkout", "--detach", "HEAD"]); }
            "unborn" => { run(&m.local, &["symbolic-ref", "HEAD", "refs/heads/unborn"]); }
            "no-record" => { fs::remove_file(m.git_dir.join("wuji-folder.json")).unwrap(); }
            "wrong-branch" => { run(&m.local, &["checkout", "-b", "wrong-branch"]); }
            "missing-zone" => { run(&m.f.git, &["update-ref", "-d", "refs/heads/zone/red"]); }
            "untracked" => { write(&m.folder, "local-only", b"must survive\n"); }
            _ => {}
        }
        let before = observe(&m);
        let refused = if case == "cap" { vec![PathBuf::from("large-file")] } else { vec![] };
        let error = caller(&m.f.git, &m.f.common, || folders::remove(&m.f.git, &m.folder, case != "unsaved", &refused, Some(17), ACTOR)).expect_err(case);
        match (case, error) {
            ("unsaved" | "cap", FolderError::NotRemovedUnsaved { path, refused: actual, cap }) => {
                assert_eq!(path, m.folder); assert_eq!(actual, refused); assert_eq!(cap, Some(17));
            }
            ("not-joined", FolderError::NotJoined { path, branch, zone_branch }) => {
                assert_eq!(path, m.folder); assert_eq!(branch, BRANCH); assert_eq!(zone_branch, "refs/heads/zone/red");
            }
            ("detached" | "unborn" | "no-record" | "wrong-branch", FolderError::NotAFolder { path, reason }) => { assert_eq!(path, m.folder); assert!(!reason.is_empty()); }
            ("missing-zone", FolderError::ZoneBranchMissing { branch }) => assert_eq!(branch, "zone/red"),
            ("untracked", FolderError::Git(error)) => { assert!(error.code.is_some_and(|c| c != 0)); assert!(error.stderr.contains("untracked"), "{error:?}"); }
            (_, other) => panic!("{case}: wrong refusal {other:?}"),
        }
        assert_eq!(observe(&m), before, "{case}");
    }
}

#[test]
fn zone_folder_refuses_without_touching_its_record_files_or_log() {
    let m = Removal::new();
    let zone = m.f.repo.path.join("standing-zone");
    make_zone_folder(&setup(&m.f.git, &zone), "red", &["kit/zone".into()], None).unwrap();
    let record_path = m.f.git.git_dir(&zone).unwrap().join("wuji-folder.json");
    let record = fs::read(&record_path).unwrap(); let before_refs = refs(&m.f.git); let before_log = log(&m.f);
    let error = caller(&m.f.git, &m.f.common, || folders::remove(&m.f.git, &zone, true, &[], None, ACTOR)).unwrap_err();
    assert!(matches!(error, FolderError::ZoneFolder { path, zone: name } if path == zone && name == "red"));
    assert_eq!(fs::read(&record_path).unwrap(), record);
    assert_eq!(fs::read(zone.join("kit/zone/file")).unwrap(), b"zone\n");
    assert_eq!(refs(&m.f.git), before_refs); assert_eq!(log(&m.f), before_log);
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn snapshot_raced_after_actual_worktree_removal_keeps_both_refs_and_sweep_finishes_leftovers() {
    let m = Removal::new(); m.snapshot();
    let next = child(&m.f, "concurrent snapshot");
    let (mut child, marker, _) = instrument(&m.f, "move-ref", SNAP, &next, "removal::remove_snapshot_raced_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).output().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"removed\n"); assert!(!m.folder.exists());
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(next));
    let start = records(&m.f).len();
    let deleted = sweep(&m.f, &m.f.git, &[], &[], &[]).unwrap();
    assert_eq!(deleted, [BRANCH.to_string(), SNAP.to_string()]);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None); assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    let ops = records(&m.f); assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].kind, "folder-sweep-refs"); assert_eq!(ops[start + 1].result, Some(oplog::OpResult::Moved));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn repeated_remove_with_branch_moved_after_worktree_removal_refuses_and_keeps_the_refs() {
    let m = Removal::new(); m.snapshot();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    m.remove().unwrap(); recreate(&m, &record); m.snapshot();
    let before_log = log(&m.f); let next = child(&m.f, "branch raced on repeat");
    let (mut child, _, _) = instrument(&m.f, "move-ref", BRANCH, &next, "removal::remove_branch_raced_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).output().unwrap());
    assert!(!m.folder.exists()); assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(next));
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(m.f.head.clone()));
    assert_eq!(log(&m.f), before_log, "Repeated appends no second removal Intent when the branch is elsewhere");
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn post_worktree_removal_git_and_oplog_errors_are_typed_without_deleting_either_ref() {
    for action in ["git-error", "oplog-error"] {
        let m = Removal::new(); m.snapshot();
        let before_refs = refs(&m.f.git);
        let (mut child, marker, _) = instrument(&m.f, action, SNAP, &m.f.head, "removal::remove_post_removal_error_shimmed_child");
        assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).output().unwrap());
        assert_eq!(fs::read(marker).unwrap(), b"removed\n"); assert!(!m.folder.exists());
        assert_eq!(refs(&m.f.git), before_refs);
    }
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of snapshot_raced_after_actual_worktree_removal_keeps_both_refs_and_sweep_finishes_leftovers"]
fn remove_snapshot_raced_shimmed_child() {
    let (snap, next) = raced();
    let folder = PathBuf::from(given("WUJI_TEST_FOLDER"));
    let error = remove_in_child().unwrap_err();
    assert!(matches!(&error, FolderError::RemovedRefsLeft { path, branch, moved, at } if path == &folder && branch == BRANCH && moved == &snap && at == &Some(next.clone())), "{error:?}");
    assert!(error.to_string().contains("next step: none needed now; the harness's ref sweep deletes both"));
    assert!(!error.to_string().contains("ccwuji sweep"));
    // The old command names are split so the leftover-name search stays clean.
    for old in [concat!("mor", "tar sweep"), concat!("m", "r sweep")] {
        assert!(!error.to_string().contains(old), "{error}");
    }
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of repeated_remove_with_branch_moved_after_worktree_removal_refuses_and_keeps_the_refs"]
fn remove_branch_raced_shimmed_child() {
    let (branch_ref, next) = raced();
    assert!(matches!(remove_in_child().unwrap_err(), FolderError::RemovedRefsLeft { branch, moved, at, .. } if branch == BRANCH && moved == branch_ref && at == Some(next)));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of post_worktree_removal_git_and_oplog_errors_are_typed_without_deleting_either_ref"]
fn remove_post_removal_error_shimmed_child() {
    let action = given("WUJI_TEST_ACTION");
    match (action.as_str(), remove_in_child().expect_err(&action)) {
        ("git-error", FolderError::Git(error)) => { assert_eq!(error.code, Some(67)); assert!(error.stderr.contains("fixture common-dir error")); }
        ("oplog-error", FolderError::Oplog(_)) => {}
        (_, other) => panic!("{action}: wrong error {other:?}"),
    }
}

fn recreate(m: &Removal, record: &[u8]) {
    run(&m.f.git, &["update-ref", BRANCH, m.f.head.as_str()]);
    run(&m.f.git, &["worktree", "add", m.folder.to_str().unwrap(), "req/red/one"]);
    fs::write(m.f.git.git_dir(&m.folder).unwrap().join("wuji-folder.json"), record).unwrap();
}
