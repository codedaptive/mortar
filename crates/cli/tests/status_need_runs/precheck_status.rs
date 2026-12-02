//! CLI status -> real Oplog recovery decisions and Gitio, without settling or moving anything.
//! Owned Fixture repositories; Testkit kills/reaps the actual CLI after its real rebase ref transaction.
use crate::support::{raw, Fixture, REQUEST};
use oplog::{OpPhase, OpRecord, RefMove};
use std::fs;
// A signal: only the test that SIGKILLs ccwuji at testkit's #!/bin/sh git shim uses these.
#[cfg(unix)]
use {crate::support::{pass_testkit_real_git, ZONE}, oplog::{KillPidProbe, PidProbe}, std::os::unix::process::ExitStatusExt,
    testkit::{path_with_first, run_with_kill_gate, write_git_path_kill_shim, KillPoint}};

// A signal: ccwuji is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn status_reads_a_killed_rebases_open_intent_as_stalled_without_writing_then_join_finishes_once() {
    let f = Fixture::new(); let old = f.save_topic(); let zone = f.advance_zone(false);
    let bin = f.common.join("precheck-status-bin"); fs::create_dir(&bin).unwrap();
    // The CLI runs git itself, so the shim's parent is the CLI that holds the caller lock; join's first update-ref is
    // its rebase transaction, and the CLI dies after it.
    write_git_path_kill_shim(&bin, 1, KillPoint::After).unwrap();
    let mut command = f.command(&f.request, &["--json", "join"]);
    command.env("PATH", path_with_first(&bin));
    pass_testkit_real_git(&mut command);
    let killed = run_with_kill_gate(&mut command, &f.common).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let holder_bytes = fs::read(f.lock_path()).unwrap();
    let holder = oplog::decode_lock_record(std::str::from_utf8(&holder_bytes).unwrap()).unwrap();
    assert!(!KillPidProbe.pid_alive(holder.pid));
    let new = f.head(); assert_ne!(new, old);
    assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(zone.clone()));
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![zone]);
    let records = f.records();
    let intents: Vec<_> = records.iter().filter(|r| r.kind == "join-rebase").collect();
    assert_eq!(intents.len(), 1); let intent = intents[0]; assert_eq!(intent.phase, OpPhase::Intent);
    assert_eq!(intent.moves, vec![RefMove { refname: REQUEST.into(), old: Some(old.clone()), new: new.clone() }]);
    assert_eq!(oplog::open_intent(&f.common, &intent.op_id).unwrap(), Some(intent.moves.clone()));
    assert!(!f.request.join("src/upstream").exists());
    let index = f.git.git_dir(&f.request).unwrap().join("index");
    let before_index = fs::read(&index).unwrap(); let before = f.observe();
    let report = f.report(&["--json", "status"], "status", 0, "stalled");
    assert_eq!(report.text("stalled_from"), old.as_str()); assert_eq!(report.text("stalled_to"), new.as_str());
    assert_eq!(report.text("next"), "ccwuji join");
    assert_eq!(f.observe(), before); assert_eq!(fs::read(&index).unwrap(), before_index);
    assert_eq!(fs::read(f.lock_path()).unwrap(), holder_bytes, "read-only status must not take over the dead lock");
    assert_eq!(oplog::open_intent(&f.common, &intent.op_id).unwrap(), Some(intent.moves.clone()));
    let finished = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(finished.text("finished_move_from"), old.as_str());
    assert_eq!(finished.text("finished_move_to"), new.as_str());
    assert_eq!(f.head(), new); assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"upstream work\n");
    assert_eq!(f.records().iter().filter(|r| r.kind == "join-rebase" && r.phase == OpPhase::Done).count(), 1);
    assert_eq!(oplog::open_intent(&f.common, &intent.op_id).unwrap(), None); assert!(!f.lock_path().exists());
    let before = f.observe(); f.report(&["--json", "join"], "join", 0, "joined"); assert_eq!(f.observe(), before);
}

#[test]
fn status_leaves_a_true_mixed_recovery_intent_open_without_inventing_a_stalled_move() {
    let f = Fixture::new(); let old = f.save_topic();
    let new = f.commit(&old, &[("src/upstream", b"mixed new tree\n")], "partially moved refs\n");
    const OTHER: &str = "refs/heads/mixed-other";
    raw(&f.git, &["update-ref", REQUEST, new.as_str()]);
    raw(&f.git, &["update-ref", OTHER, old.as_str()]);
    let intent = OpRecord {
        op_id: "precheck-status-mixed".into(), key: "join-rebase:precheck-status-mixed".into(),
        kind: "join-rebase".into(), actor: "core/task".into(), reason: "mixed recovery fixture".into(),
        at: 1_700_000_000, phase: OpPhase::Intent, result: None,
        moves: vec![
            RefMove { refname: REQUEST.into(), old: Some(old.clone()), new: new.clone() },
            RefMove { refname: OTHER.into(), old: Some(old.clone()), new: new.clone() },
        ],
    };
    oplog::append_valued_record(&f.common, &intent, &[]).unwrap();
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), Some(new)); assert_eq!(f.git.read_ref(OTHER).unwrap(), Some(old));
    let before = f.observe();
    let index = f.git.git_dir(&f.request).unwrap().join("index"); let before_index = fs::read(&index).unwrap();
    let report = f.report(&["--json", "status"], "status", 0, "unsaved");
    assert!(report.is_null("stalled_from")); assert!(report.is_null("stalled_to"));
    assert_eq!(report.text("next"), "ccwuji save \"<sentence>\"");
    assert_eq!(f.observe(), before); assert_eq!(fs::read(&index).unwrap(), before_index);
    assert_eq!(oplog::open_intent(&f.common, &intent.op_id).unwrap(), Some(intent.moves.clone()));
    assert!(matches!(oplog::recover(&f.git, &f.common), Err(oplog::OplogError::Mixed { .. })));
    assert_eq!(f.observe(), before); assert!(!f.lock_path().exists());
}
