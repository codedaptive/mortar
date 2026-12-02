use std::fs;

use crate::support::RenameLayout;
use oplog::{apply, move_old_refs, move_store_folder, read_op_log, ApplyOutcome, FolderMoved, KillPidProbe, Op, OpPhase, RefMove, RenameError};

#[test]
fn legacy_layout_moves_and_remains_usable() {
    let f = RenameLayout::new();
    let moved = move_store_folder(&f.common).unwrap();
    assert!(moved.folder);
    let mut actual = moved.files;
    actual.sort();
    let mut expected = vec![
        f.common.join("wuji-folder.json"), f.common.join("wuji-join.json"),
        f.common.join("wuji-commit-files-pending"), f.worktree_git.join("wuji-folder.json"),
        f.worktree_git.join("wuji-join.json"), f.worktree_git.join("wuji-commit-files-pending"),
    ];
    expected.sort();
    assert_eq!(actual, expected);
    assert!(moved.left_old.is_empty());
    assert!(!f.common.join("mortar").exists());
    assert_eq!(fs::read(f.common.join("wuji/oplog.jsonl")).unwrap(), f.old_log);
    assert_eq!(fs::read(f.common.join("wuji/guard.json")).unwrap(), b"old guard\n");
    assert!(f.common.join("wuji/locks").is_dir());
    for dir in [&f.common, &f.worktree_git] {
        for (old, new, value) in [("mortar-folder.json", "wuji-folder.json", "folder"), ("mortar-join.json", "wuji-join.json", "join"), ("mortar-commit-files-pending", "wuji-commit-files-pending", "pending")] {
            assert!(!dir.join(old).exists());
            assert_eq!(fs::read_to_string(dir.join(new)).unwrap(), value);
        }
    }
    let old = read_op_log(&f.common).unwrap();
    assert_eq!(old.records.len(), 1);
    assert_eq!(old.records[0].op_id, "old-op");
    assert_eq!(old.records[0].moves[0].refname, "refs/mortar/a");
    assert!(matches!(move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap(), Some(ApplyOutcome::Done(_))));
    assert_eq!(f.refs(), f.new_refs());
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(&log.records[..1], &old.records);
    assert_eq!(log.records.len(), 3);
    assert_eq!(log.records[1].phase, OpPhase::Intent);
    assert_eq!(log.records[2].phase, OpPhase::Done);
    assert_eq!(log.records[2].kind, "rename-refs");
    assert_eq!(log.records[2].actor, "rename-actor");
    let op = Op { op_id: "following-op".into(), key: "following-key".into(), kind: "save".into(), actor: "next-actor".into(), reason: "use moved store".into(), at: 101, moves: vec![RefMove { refname: "refs/wuji/next".into(), old: None, new: f.oid.clone() }] };
    assert!(matches!(apply(&f.git, &f.common, &op).unwrap(), ApplyOutcome::Done(_)));
    let bytes = fs::read(f.common.join("wuji/oplog.jsonl")).unwrap();
    assert_eq!(move_store_folder(&f.common).unwrap(), FolderMoved::default());
    assert!(move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap().is_none());
    assert_eq!(fs::read(f.common.join("wuji/oplog.jsonl")).unwrap(), bytes);
    assert!(f.refs().contains(&format!("refs/wuji/next {}\n", f.oid)));
}

#[test]
fn both_folders_refuse_without_changing_layout() {
    let f = RenameLayout::new();
    fs::create_dir(f.common.join("wuji")).unwrap();
    fs::write(f.common.join("wuji/guard.json"), b"new guard").unwrap();
    match move_store_folder(&f.common).unwrap_err() {
        RenameError::BothFolders { old, new } => {
            assert_eq!(old, f.common.join("mortar"));
            assert_eq!(new, f.common.join("wuji"));
        }
        error => panic!("expected BothFolders: {error:?}"),
    }
    assert_eq!(fs::read(f.common.join("mortar/oplog.jsonl")).unwrap(), f.old_log);
    assert_eq!(fs::read(f.common.join("mortar/guard.json")).unwrap(), b"old guard\n");
    assert!(f.common.join("mortar/locks").is_dir());
    assert_eq!(fs::read(f.common.join("wuji/guard.json")).unwrap(), b"new guard");
    for dir in [&f.common, &f.worktree_git] {
        for (old, new, value) in [("mortar-folder.json", "wuji-folder.json", "folder"), ("mortar-join.json", "wuji-join.json", "join"), ("mortar-commit-files-pending", "wuji-commit-files-pending", "pending")] {
            assert_eq!(fs::read_to_string(dir.join(old)).unwrap(), value);
            assert!(!dir.join(new).exists());
        }
    }
    assert_eq!(f.refs(), f.old_refs());
}

#[test]
fn files_with_new_names_leave_old_and_report_them() {
    let f = RenameLayout::new();
    fs::write(f.common.join("wuji-folder.json"), b"new folder").unwrap();
    fs::write(f.worktree_git.join("wuji-join.json"), b"new join").unwrap();
    let moved = move_store_folder(&f.common).unwrap();
    let mut left = moved.left_old;
    left.sort();
    let mut expected = vec![f.common.join("mortar-folder.json"), f.worktree_git.join("mortar-join.json")];
    expected.sort();
    assert_eq!(left, expected);
    assert_eq!(fs::read(f.common.join("mortar-folder.json")).unwrap(), b"folder");
    assert_eq!(fs::read(f.common.join("wuji-folder.json")).unwrap(), b"new folder");
    assert_eq!(fs::read(f.worktree_git.join("mortar-join.json")).unwrap(), b"join");
    assert_eq!(fs::read(f.worktree_git.join("wuji-join.json")).unwrap(), b"new join");
}

#[test]
fn unmoved_folder_refuses_refs_without_creating_store() {
    let f = RenameLayout::new();
    match move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap_err() {
        RenameError::FolderNotMoved { old } => assert_eq!(old, f.common.join("mortar")),
        error => panic!("expected FolderNotMoved: {error:?}"),
    }
    assert!(!f.common.join("wuji").exists());
    assert_eq!(fs::read(f.common.join("mortar/oplog.jsonl")).unwrap(), f.old_log);
    assert_eq!(f.refs(), f.old_refs());
}

#[test]
fn no_old_refs_does_not_create_a_store() {
    let f = RenameLayout::new();
    for name in ["refs/mortar/a", "refs/mortar/nested/b", "refs/mortar-backup/saved"] {
        testkit::raw_git(&f.repo.path, &["update-ref", "-d", name], &testkit::RawGitOpts::default());
    }
    assert!(move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap().is_none());
    assert!(!f.common.join("wuji").exists());
    assert_eq!(fs::read(f.common.join("mortar/oplog.jsonl")).unwrap(), f.old_log);
}
