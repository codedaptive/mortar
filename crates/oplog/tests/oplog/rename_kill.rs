use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;

use crate::support::RenameLayout;
use oplog::{append_op_record, move_old_refs, move_store_folder, read_op_log, recover, KillPidProbe, OpPhase, OpRecord, RefMove};
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};

#[test]
fn killed_ref_transaction_recovers_and_repeats_once() {
    for point in [KillPoint::Before, KillPoint::After] {
        let f = RenameLayout::new();
        move_store_folder(&f.common).unwrap();
        let shim = f.repo.path.join("kill-shim");
        std::fs::create_dir(&shim).unwrap();
        write_git_path_kill_shim(&shim, 1, point).unwrap();
        let mut child = test_child("rename_kill::rename_kill_worker").unwrap();
        child.env("PATH", path_with_first(&shim)).env("WUJI_TEST_REPO", &f.repo.path);
        let output = run_with_kill_gate(&mut child, &f.repo.path).unwrap();
        assert_eq!(output.status.signal(), Some(9), "{point:?}: stdout {}; stderr {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        let log = read_op_log(&f.common).unwrap();
        assert_eq!(log.records.len(), 2);
        assert_eq!(log.records[1].kind, "rename-refs");
        assert_eq!(log.records[1].phase, OpPhase::Intent);
        assert_eq!(f.refs(), if point == KillPoint::Before { f.old_refs() } else { f.new_refs() });
        recover(&f.git, &f.common).unwrap();
        let closed = read_op_log(&f.common).unwrap();
        assert_eq!(closed.records.len(), 3);
        assert_eq!(closed.records[2].op_id, log.records[1].op_id);
        assert_eq!(closed.records[2].phase, if point == KillPoint::Before { OpPhase::Failed } else { OpPhase::Done });
        move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap();
        assert_eq!(f.refs(), f.new_refs());
        let done = read_op_log(&f.common).unwrap();
        assert_eq!(done.records.iter().filter(|r| r.kind == "rename-refs" && r.phase == OpPhase::Done).count(), 1);
        let bytes = std::fs::read(f.common.join("wuji/oplog.jsonl")).unwrap();
        assert!(move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap().is_none());
        assert_eq!(std::fs::read(f.common.join("wuji/oplog.jsonl")).unwrap(), bytes);
    }
}

#[test]
fn rename_kill_repeat_settles_only_rename_intents() {
    let f = RenameLayout::new();
    move_store_folder(&f.common).unwrap();
    let shim = f.repo.path.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::Before).unwrap();
    let mut child = test_child("rename_kill::rename_kill_worker").unwrap();
    child.env("PATH", path_with_first(&shim)).env("WUJI_TEST_REPO", &f.repo.path);
    let output = run_with_kill_gate(&mut child, &f.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "stdout {}; stderr {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let log = read_op_log(&f.common).unwrap();
    let killed: Vec<_> = log.records.iter().filter(|r| r.kind == "rename-refs" && r.phase == OpPhase::Intent).collect();
    assert_eq!(killed.len(), 1);
    let killed_id = killed[0].op_id.clone();

    append_op_record(&f.common, &OpRecord {
        op_id: "other-join-op".to_string(),
        key: "other-join-key".to_string(),
        kind: "join".to_string(),
        actor: "join-actor".to_string(),
        reason: "join a zone".to_string(),
        at: 100,
        phase: OpPhase::Intent,
        moves: vec![RefMove { refname: "refs/heads/unrelated-join".to_string(), old: None, new: f.oid.clone() }],
        result: None,
    }).unwrap();

    move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap();
    assert_eq!(f.refs(), f.new_refs());
    let log = read_op_log(&f.common).unwrap();
    assert!(log.records.iter().any(|r| r.op_id == killed_id && r.kind == "rename-refs" && r.phase == OpPhase::Failed), "killed rename intent must close failed");
    assert!(!log.records.iter().any(|r| r.op_id == killed_id && r.phase == OpPhase::Done));
    let done: Vec<_> = log.records.iter().filter(|r| r.kind == "rename-refs" && r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert_ne!(done[0].op_id, killed_id);
    assert!(!log.records.iter().any(|r| r.op_id == "other-join-op" && matches!(r.phase, OpPhase::Done | OpPhase::Failed)));

    assert!(move_old_refs(&f.git, &f.common, "rename-actor", &KillPidProbe).unwrap().is_none());
    recover(&f.git, &f.common).unwrap();
    let log = read_op_log(&f.common).unwrap();
    assert!(!log.records.iter().any(|r| r.op_id == killed_id && r.phase == OpPhase::Done));
    assert!(log.records.iter().any(|r| r.op_id == "other-join-op" && r.phase == OpPhase::Failed));
    assert_eq!(log.records.iter().filter(|r| r.kind == "rename-refs" && r.phase == OpPhase::Done).count(), 1);
}

#[test]
#[ignore = "subprocess entry point for the SIGKILL test"]
fn rename_kill_worker() {
    let repo = PathBuf::from(std::env::var_os("WUJI_TEST_REPO").unwrap());
    move_old_refs(&gitio::Git::new(&repo), &repo.join(".git"), "rename-actor", &KillPidProbe).unwrap();
}
