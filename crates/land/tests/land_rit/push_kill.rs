//! Public publish -> real push boundary -> SIGKILL by testkit's verb kill shim; the kill gate reaps the worker first.
//! No seeded intent or private producer/codec: the worker itself opens the actual remote-marked intent.
use crate::{owed_ops::refs, push_fixture::{with_lock, Prepared, ACTOR, ANSWER}};
use gitio::Git;
use oplog::{KillPidProbe, LockName};
use std::{fs, os::unix::process::ExitStatusExt, path::PathBuf};
use testkit::KillPoint;

/// Kills a publish worker at its first push, before or after running it, leaving the push intent open.
pub fn interrupt(p: &Prepared, point: KillPoint) {
    let shim = p.kill_shim(); fs::create_dir(&shim).unwrap();
    testkit::write_git_path_verb_kill_shim(&shim, "push", 1, point).unwrap();
    let output = testkit::run_with_kill_gate(&mut p.child("push_kill::rit_remote_push_worker", &shim), &p.f.git.repo).unwrap();
    assert_eq!(output.status.signal(), Some(9), "actual publish worker must be killed: {output:?}");
    assert_eq!(p.push_count(), 1);
}

/// The repository and common folder a parent's child names in RIT_REPO and RIT_COMMON.
fn worker_git() -> (Git, PathBuf) {
    (Git::new(std::env::var_os("RIT_REPO").unwrap()), std::env::var_os("RIT_COMMON").unwrap().into())
}

#[test]
#[ignore = "subprocess entry only; parents select it with Testkit and verify its SIGKILL/reap"]
fn rit_remote_push_worker() {
    let (git, common) = worker_git();
    let answer = oplog::with_lock(&git, &common, &LockName::Land, "rit3-killed-worker", &KillPidProbe, || {
        oplog::recover(&git, &common).unwrap();
        land::publish(&git, &refs(), ACTOR)
    });
    panic!("the selected push boundary must kill this worker before publish returns: {answer:?}");
}

#[test]
#[ignore = "subprocess entry only; Prepared::publish_in_child runs it and reads its answer line"]
fn rit_publish_worker() {
    let (git, common) = worker_git();
    let answer = oplog::with_lock(&git, &common, &LockName::Land, "rit3-publish-worker", &KillPidProbe, || {
        oplog::recover(&git, &common).unwrap();
        Ok::<_, oplog::OplogError>(land::publish(&git, &refs(), ACTOR))
    }).unwrap();
    // The leading newline keeps the answer off libtest's own `test ... ` line.
    println!("\n{ANSWER}{answer:?}");
}

#[test]
#[ignore = "subprocess entry only; recover_leaves_open runs it with a git that fails every call"]
fn rit_recover_worker() {
    let (git, common) = worker_git();
    oplog::with_lock(&git, &common, &LockName::Land, "rit3-recover-worker", &KillPidProbe, || {
        assert_eq!(oplog::recover(&git, &common).unwrap(), vec![]);
        assert_eq!(oplog::recover(&git, &common).unwrap(), vec![]);
        Ok::<_, oplog::OplogError>(())
    }).unwrap();
}

/// Recovery runs in a child whose PATH git fails every call and appends to a marker file on each call: marked remote
/// intents need no git reads. The dead worker's lock is taken over first, with real git, so the child's lock is a fresh one.
/// This is an outcome assertion on a real durable intent, not a fake publish result.
pub fn recover_leaves_open(p: &Prepared) {
    with_lock(p, || Ok::<_, oplog::OplogError>(()));
    let path = p.f.common.join("wuji").join("oplog.jsonl");
    let before = fs::read(&path).unwrap();
    let no_git = p.f.git.repo.join("rit3-no-git");
    let called = p.f.git.repo.join("rit3-recovery-called");
    fs::create_dir_all(&no_git).unwrap();
    testkit::write_git_path_shim(&no_git, b"printf 'called\\n' >> \"$RIT_RECOVERY_CALLED\"\nexit 1\n").unwrap();
    let output = p.child("push_kill::rit_recover_worker", &no_git).env("RIT_RECOVERY_CALLED", &called).output().unwrap();
    assert!(output.status.success(), "recovery worker failed: {output:?}");
    assert!(!called.exists(), "local recovery must not even invoke Git for this marked remote intent");
    assert_eq!(fs::read(&path).unwrap(), before, "local recovery must not close/rewrite the marked push");
    let plain = oplog::read_op_log(&p.f.common).unwrap().records;
    assert_eq!(oplog::open_intents(&plain), vec![&p.pushes()[0].record]);
    let marked = oplog::read_marked_log(&p.f.common).unwrap().records;
    let valued = oplog::read_valued_log(&p.f.common).unwrap().records;
    assert_eq!(plain, marked.iter().map(|m| m.record.clone()).collect::<Vec<_>>());
    assert_eq!(valued.iter().map(|v| v.record.clone()).collect::<Vec<_>>(), plain);
    assert!(marked.iter().zip(&valued).all(|(m, v)| m.values == v.values));
}
