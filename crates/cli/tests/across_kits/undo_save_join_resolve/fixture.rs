//! Reuses after_publish's and snapshot_overlap_disk_sweep's owned repositories and full folder/ref/log observation,
//! not a second whole-kit fake.
pub use crate::snapshot_overlap_disk_sweep::fixture::{observe, ref_at, World};
use crate::{json::{check, Report}, support::REQUEST};
use gitio::Oid;
use oplog::{OpPhase, OpRecord};
use std::{fs, path::Path};

pub fn agent(w: &World, path: &Path, words: &[&str], exit: i32, outcome: &str) -> Report {
    let mut c = w.s.f.command(path, &["--json"]); c.args(words);
    check(c.output().unwrap(), words[0], exit, outcome)
}
pub fn ours(w: &World, words: &[&str], exit: i32, outcome: &str) -> Report { agent(w, &w.s.f.request, words, exit, outcome) }
pub fn done(w: &World, kind: &str) -> Vec<OpRecord> {
    w.s.f.records().into_iter().filter(|r| r.kind == kind && r.phase == OpPhase::Done).collect()
}
pub fn rebase(w: &World) -> (Oid, Oid, Oid) {
    let old = w.s.f.save_topic(); let zone = w.s.f.advance_zone(false);
    ours(w, &["join"], 0, "rebased"); let new = w.s.f.head();
    assert_ne!(new, old); assert_eq!(w.s.f.git.commit_info(&new).unwrap().parents, vec![zone.clone()]);
    assert_eq!(fs::read(w.s.f.request.join("src/upstream")).unwrap(), b"upstream work\n");
    (old, new, zone)
}
pub fn index_at(w: &World, path: &Path, commit: &Oid) {
    assert_eq!(w.s.f.git.index_tree(path).unwrap(), w.s.f.git.commit_info(commit).unwrap().tree);
}
pub fn assert_one_undo(w: &World, target: &OpRecord, old: &Oid, new: &Oid) -> OpRecord {
    let records = done(w, "undo"); assert_eq!(records.len(), 1);
    let r = records[0].clone(); assert_eq!(r.actor, "core/task");
    assert_eq!(r.key, format!("undo:{}", target.op_id));
    assert_eq!(r.reason, format!("undo of {} op {}", target.kind, target.op_id));
    assert_eq!(r.moves.len(), 1); assert_eq!(r.moves[0].refname, REQUEST);
    assert_eq!(r.moves[0].old, Some(old.clone())); assert_eq!(r.moves[0].new, *new); r
}
/// Kills the actual CLI `verb` run at its first git call, of any verb, once the op log holds a Done record of `kind`
/// (testkit's first-call kill shim gated on that line), so the kill lands after the op is durably Done and before
/// the folder step that follows it. The caller's op log must hold no Done record of `kind` before the run. Then
/// checks the worker died of SIGKILL holding join-core.lock and was reaped, and `kind` has its one Done record.
// A git shim script and a signal: the first-call kill shim is a #!/bin/sh script run as `git` that ends the CLI by SIGKILL.
#[cfg(unix)]
pub fn kill_before_step(w: &World, verb: &str, kind: &str) {
    use std::os::unix::process::ExitStatusExt;
    use testkit::{path_with_first, run_with_kill_gate, write_git_path_first_call_kill_shim, KillPoint};
    let dir = w.s.f.common.join(format!("undo-save-join-resolve-{verb}-shim")); fs::create_dir(&dir).unwrap();
    write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&w.s.f.common),
        &format!(r#""kind":"{kind}".*"phase":"done""#), KillPoint::Before).unwrap();
    let mut c = w.s.f.command(&w.s.f.request, &["--json", verb]); c.env("PATH", path_with_first(&dir));
    let output = run_with_kill_gate(&mut c, &w.s.f.common).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    let holder = fs::read_to_string(w.s.f.lock_path()).unwrap();
    let pid = oplog::decode_lock_record(&holder).unwrap().pid;
    assert!(!oplog::PidProbe::pid_alive(&oplog::KillPidProbe, pid), "the killed lock holder must be reaped");
    assert_eq!(done(w, kind).len(), 1, "the real op must be durably Done before the missing folder step");
}
// A git shim script and a signal: only killed.rs, whose cases need the kill shim, reads it.
#[cfg(unix)]
pub fn clean_index_bytes(w: &World) -> Vec<u8> { crate::support::raw(&w.s.f.local(), &["ls-files", "--stage", "-z"]) }
