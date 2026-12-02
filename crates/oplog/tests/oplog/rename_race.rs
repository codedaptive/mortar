use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Stdio;

use crate::support::RenameLayout;
use oplog::{move_old_refs, move_store_folder, read_op_log, ApplyOutcome, KillPidProbe, LockError, OpPhase, RenameError};
use testkit::test_child;

#[test]
fn two_processes_race_the_legacy_move() {
    let f = RenameLayout::new();
    let mut children = Vec::new();
    for _ in 0..2 {
        let child = test_child("rename_race::rename_race_worker").unwrap()
            .env("WUJI_TEST_REPO", &f.repo.path)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
            .spawn().unwrap();
        children.push(child);
    }
    for child in &mut children {
        let mut ready = [0];
        child.stderr.as_mut().unwrap().read_exact(&mut ready).unwrap();
        assert_eq!(ready, *b"R");
    }
    for child in &mut children {
        child.stdin.take().unwrap().write_all(b"x").unwrap();
    }
    let mut outputs = Vec::new();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "stdout {}; stderr {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        outputs.push(String::from_utf8(output.stdout).unwrap());
    }
    assert!(outputs.iter().any(|s| s.contains("FOLDER_MOVED=true")));
    assert_eq!(outputs.iter().filter(|s| s.contains("REFS_DONE")).count(), 1);
    assert!(outputs.iter().all(|s| s.contains("REFS_DONE") || s.contains("REFS_NONE") || s.contains("REFS_HELD")));
    assert!(!f.common.join("mortar").exists());
    assert!(f.common.join("wuji").is_dir());
    assert_eq!(f.refs(), f.new_refs());
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.iter().filter(|r| r.kind == "rename-refs" && r.phase == OpPhase::Done).count(), 1);
}

#[test]
#[ignore = "subprocess entry point for the race test"]
fn rename_race_worker() {
    let repo = PathBuf::from(std::env::var_os("WUJI_TEST_REPO").unwrap());
    std::io::stderr().write_all(b"R").unwrap();
    std::io::stdin().read_exact(&mut [0]).unwrap();
    let common = repo.join(".git");
    let moved = move_store_folder(&common).unwrap();
    println!("FOLDER_MOVED={}", moved.folder);
    match move_old_refs(&gitio::Git::new(&repo), &common, "race-actor", &KillPidProbe) {
        Ok(Some(ApplyOutcome::Done(_))) => println!("REFS_DONE"),
        Ok(None) => println!("REFS_NONE"),
        Err(RenameError::Lock(LockError::Held { .. })) => println!("REFS_HELD"),
        other => panic!("unexpected ref move result: {other:?}"),
    }
}
