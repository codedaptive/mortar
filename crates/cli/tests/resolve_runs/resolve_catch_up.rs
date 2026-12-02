//! Actual ccwuji resolve SIGKILL after durable final op/state removal -> next ccwuji join, through
//! CLI read_pending_move/finish_pending_move, Oplog, Snapshot, Join and Folders/Gitio, killed by the Testkit kill
//! gate at the first git call after the resolve's join-rebase Done record. No timing oracle.
use crate::{objects::{assert_one_rebase, tree}, paused::Paused, support::*};
use oplog::{KillPidProbe, OpPhase, PidProbe};
use std::{fs, os::unix::process::ExitStatusExt};
use testkit::KillPoint;

#[test]
fn killed_resolve_after_final_done_op_and_removed_state_is_finished_from_folder_tree_by_next_join_once() {
    let r = Paused::new(false); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n");
    let expected_tree = tree(f, &r.old, &[("src/file", b"chosen resolution\n")], &[], &[]);
    let index_before = raw(&f.local(), &["ls-files", "--stage", "-z"]);
    let state_before = fs::read_to_string(&r.state).unwrap();
    let state_before = state_before.strip_suffix('\n').expect("state file's trailing newline").to_string();
    let dir = f.common.join("resolve-git-shim"); fs::create_dir(&dir).unwrap();
    // Killed at the first git call, of any verb, once the resolve's join-rebase Done line is in the op log. Join removes
    // the state file right after that line with no git call between, so the kill comes after the removal and before
    // the folder record's rewrite and the folder move.
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&f.common),
        r#""kind":"join-rebase".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut command = f.command(&f.request, &["--json", "resolve"]);
    command.env("PATH", testkit::path_with_first(&dir));
    let killed = testkit::run_with_kill_gate(&mut command, &f.common).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    // The killed child still holds the join lock: its record names the pid, which the gate saw reaped.
    let holder = oplog::decode_lock_record(&fs::read_to_string(f.lock_path()).unwrap()).unwrap();
    assert!(!KillPidProbe.pid_alive(holder.pid), "shared gate acknowledged kernel reaping before wrapper release");
    let new = f.head(); assert_ne!(new, r.old); assert!(!r.state.exists());
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![r.zone.clone()]);
    assert_eq!(f.blob(&new, "src/file"), b"chosen resolution\n");
    assert_eq!(f.blob(&new, "src/upstream"), b"advanced zone work\n");
    assert!(!f.request.join("src/upstream").exists());
    assert_eq!(raw(&f.local(), &["ls-files", "--stage", "-z"]), index_before);
    assert_one_rebase(f, &r.old, &new);
    let valued = oplog::read_valued_log(&f.common).unwrap();
    let done = valued.records.iter().find(|v| v.record.kind == "join-rebase" && v.record.phase == OpPhase::Done).unwrap();
    let folder_value = ("folder_tree".to_string(), expected_tree.as_str().to_string());
    // Pin all four values in order, including the pre-resolve state text: the bases are the cut tip the paused join
    // started from and the zone tip it was replayed onto, each a plain request's base.
    let base = |oid: &gitio::Oid| format!("{{\"base\":\"{oid}\",\"partners\":[]}}");
    assert_eq!(done.values, vec![folder_value, ("join_state".to_string(), state_before),
        ("base_before".to_string(), base(&f.base)), ("base_after".to_string(), base(&r.zone))]);
    assert_eq!(oplog::open_intent(&f.common, &done.record.op_id).unwrap(), None);
    let snap = f.git.read_ref(SNAP).unwrap().unwrap();
    assert_eq!(f.blob(&snap, "src/file"), b"chosen resolution\n");
    // Status need not call a marker-written index stalled; the next binary join must consume this tree.
    let before_read = f.observe(); let pending = f.last_move();
    assert_eq!(pending.record.op_id, done.record.op_id);
    let movement = pending.record.moves.iter().find(|m| m.refname == REQUEST).unwrap();
    assert_eq!(movement.old.as_ref(), Some(&r.old)); assert_eq!(movement.new, new);
    assert_eq!(pending.values[0], ("folder_tree".into(), expected_tree.to_string()));
    assert_eq!(f.observe(), before_read);
    let report = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(report.text("finished_move_from"), r.old.as_str());
    assert_eq!(report.text("finished_move_to"), new.as_str());
    assert!(!report.flag("saved_written"), "catch-up must precede saving the old folder as request work");
    assert_eq!(f.head(), new); assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(new.clone()));
    // The join after catch-up then fast-forwards the zone, unlike resolve itself.
    assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(new.clone()));
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"chosen resolution\n");
    assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"advanced zone work\n");
    assert_eq!(raw(&f.local(), &["write-tree"]), format!("{}\n", f.git.commit_info(&new).unwrap().tree).as_bytes());
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    assert_one_rebase(f, &r.old, &new); assert!(!r.state.exists()); assert!(!f.lock_path().exists());
    let before_repeat = f.observe();
    let repeat = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(repeat.text("finished_move_to"), new.as_str()); assert!(!repeat.flag("saved_written"));
    assert_eq!(f.observe(), before_repeat); assert!(!f.lock_path().exists());
}
