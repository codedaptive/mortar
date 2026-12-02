//! Actual killed-move and unmerged-index status boundaries (positive cases).
//! The staged-after-finished case is not covered here.
use crate::{observe::*, support::*};
use gitio::IndexTreeError;
use testkit::raw_git;
// A signal: only the test that SIGKILLs ccwuji at testkit's #!/bin/sh git shim uses these.
#[cfg(unix)]
use {oplog::{KillPidProbe, OpPhase, PidProbe}, std::{fs, os::unix::process::ExitStatusExt}, testkit::KillPoint};

// A signal: ccwuji is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn status_reads_a_reaped_join_killed_after_done_without_recovering_or_moving_the_folder() {
    // actual ccwuji join -> Join/Oplog Done -> Testkit kill/reap gate -> ccwuji status -> Gitio copied index.
    let f = Fixture::new(); let old = f.save_topic(); let zone = f.advance_zone(false);
    // Join may refresh stat-cache bytes; the killed movement must retain the old semantic index/tree.
    // Status's stricter RAW-index invariance is captured separately by status(), AFTER the kill.
    let old_index = raw(&f.local(), &["ls-files", "--stage", "-z"]);
    let old_tree = f.git.commit_info(&old).unwrap().tree;
    let dir = f.common.join("status-kill-git"); fs::create_dir(&dir).unwrap();
    // Killed at the first git call, of any verb, once the join-rebase Done line is in the op log (the fixture's save
    // logs none): after the request ref moved, before the folder record's rewrite and the folder move. The gate reaps
    // the actual ccwuji child before releasing the shim.
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&f.common),
        r#""kind":"join-rebase".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut command = f.command(&f.request, &["--json", "join"]);
    command.env("PATH", testkit::path_with_first(&dir));
    let killed = testkit::run_with_kill_gate(&mut command, &f.common).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    // The killed child still holds the join lock: its record names the pid, which the gate saw reaped.
    let holder = fs::read(f.lock_path()).unwrap();
    let pid = oplog::decode_lock_record(std::str::from_utf8(&holder).unwrap()).unwrap().pid;
    assert!(!KillPidProbe.pid_alive(pid), "shared gate acknowledged kernel reaping before wrapper release");
    let new = f.head(); assert_ne!(new, old);
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![zone]);
    assert_eq!(raw(&f.local(), &["ls-files", "--stage", "-z"]), old_index);
    assert_eq!(f.local().index_tree(&f.request).unwrap(), old_tree);
    assert!(!f.request.join("src/upstream").exists());
    let records = f.records(); let rebase: Vec<_> = records.iter().filter(|r| r.kind == "join-rebase").collect();
    assert_eq!(rebase.len(), 2); assert_eq!(rebase[0].phase, OpPhase::Intent); assert_eq!(rebase[1].phase, OpPhase::Done);
    assert_eq!(rebase[0].op_id, rebase[1].op_id);
    let report = status(&f, "stalled");
    assert_eq!(report.text("stalled_from"), old.as_str()); assert_eq!(report.text("stalled_to"), new.as_str());
    assert_eq!(report.text("next"), "ccwuji join"); assert_eq!(fs::read(f.lock_path()).unwrap(), holder, "status ran no recover");
    f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(f.head(), new); assert!(!f.lock_path().exists());
    assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"upstream work\n");
    let finished = status(&f, "joined");
    assert!(finished.is_null("stalled_from")); assert!(finished.is_null("stalled_to"));
    assert_eq!(finished.text("next"), "wait for the zone's tests");
    assert_eq!(f.records().iter().filter(|r| r.kind == "join-rebase" && r.phase == OpPhase::Done).count(), 1);
}

#[test]
fn status_unmerged_real_index_is_conflicted_not_a_stalled_move() {
    // Status first exposes a real stall; actual Gitio index_tree must then classify copied unmerged entries.
    let f = Fixture::new(); let (old, new, _) = f.pending_rebase();
    let pending = status(&f, "stalled");
    assert_eq!(pending.text("stalled_from"), old.as_str()); assert_eq!(pending.text("stalled_to"), new.as_str());
    let mut ids = Vec::new();
    for bytes in [b"base\n".as_slice(), b"ours\n", b"theirs\n"] {
        ids.push(oid(&raw_git(&f.git.repo, &["hash-object", "-w", "--stdin"], &stdin(bytes)).stdout));
    }
    let input = format!("0 {}\tsrc/file\n100644 {} 1\tsrc/file\n100644 {} 2\tsrc/file\n100644 {} 3\tsrc/file\n",
        "0".repeat(40), ids[0], ids[1], ids[2]);
    raw_git(&f.request, &["update-index", "--index-info"], &stdin(input.as_bytes()));
    assert!(matches!(f.local().index_tree(&f.request), Err(IndexTreeError::Unmerged { paths })
        if paths == vec![std::path::PathBuf::from("src/file")]));
    f.write("src/file", b"unmerged local work differs from the last snapshot\n");
    let report = status(&f, "unsaved");
    assert_eq!(report.strings("conflicted"), &["src/file"]);
    assert!(report.is_null("stalled_from")); assert!(report.is_null("stalled_to"));
    assert_eq!(report.text("next"), "ccwuji save \"<sentence>\"");
}
