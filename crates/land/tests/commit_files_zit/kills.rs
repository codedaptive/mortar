//! commit_files_with_commit_hooks killed by SIGKILL before or after its update-ref: testkit's PATH kill shim, first on
//! the worker's PATH and held by the kill gate rather than timing, then oplog::recover, then the same
//! commit_files_with_commit_hooks again.

use crate::fixture::{refs, Fixture, ACTOR, RECEIPT};
use gitio::{Git, Oid};
use land::{commit_files_with_commit_hooks, publish, CommitFilesAnswer, PublishAnswer};
use oplog::{recover, OpPhase};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};

/// commit_files_with_commit_hooks run by the worker on a landed fixture, killed at its first update-ref (the one that moves
/// integration) at `point`.
fn kill(point: KillPoint) -> (Fixture, Oid) {
    let (fx, squash, _) = Fixture::landed();
    fx.receipt();
    let shim = fx.common.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, point).unwrap();
    let mut child = test_child("kills::commit_worker").unwrap();
    child.env("PATH", path_with_first(&shim)).env("MORTAR_TEST_FOLDER", &fx.folder);
    let output = run_with_kill_gate(&mut child, &fx.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "worker: {:?}\n{}\n{}", output.status,
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    (fx, squash.commit)
}

fn pending(fx: &Fixture, landed: &Oid) -> Oid {
    let text = fx.state().unwrap();
    let prefix = fx.state_text(landed, landed, None).strip_suffix("}\n").unwrap().to_string();
    let hex = text.strip_prefix(&format!("{prefix},\"pending\":\"")).unwrap().strip_suffix("\"}\n").unwrap();
    let commit = Oid::parse(hex).unwrap();
    assert_eq!(text, fx.state_text(landed, landed, Some(&commit)));
    commit
}

#[test]
fn killed_before_update_ref_recovers_failed_then_repeat_moves_once() {
    let (fx, landed) = kill(KillPoint::Before);
    let killed_commit = pending(&fx, &landed);
    fx.assert_commit(&killed_commit, &landed);
    assert_eq!(fx.branch("integration"), landed);
    assert_eq!(fx.phases(), vec![OpPhase::Intent]);
    assert_eq!(recover(&fx.git, &fx.common).unwrap().iter().map(|r| r.phase).collect::<Vec<_>>(), vec![OpPhase::Failed]);
    let git = Git::new(&fx.folder);
    let CommitFilesAnswer::Committed { commit } = commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap() else {
        panic!("repeat must move integration");
    };
    assert_eq!(fx.branch("integration"), commit);
    fx.assert_commit(&commit, &landed);
    assert_eq!(fx.phases(), vec![OpPhase::Intent, OpPhase::Failed, OpPhase::Intent, OpPhase::Done]);
    assert_eq!(fx.state(), Some(fx.state_text(&landed, &commit, None)));
}

#[test]
fn killed_after_update_ref_recovers_done_repeats_same_and_publishes() {
    let (fx, landed) = kill(KillPoint::After);
    let commit = pending(&fx, &landed);
    assert_eq!(fx.branch("integration"), commit);
    fx.assert_commit(&commit, &landed);
    assert_eq!(fx.phases(), vec![OpPhase::Intent]);
    assert_eq!(recover(&fx.git, &fx.common).unwrap().iter().map(|r| r.phase).collect::<Vec<_>>(), vec![OpPhase::Done]);
    let git = Git::new(&fx.folder);
    assert_eq!(commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap(), CommitFilesAnswer::Same);
    assert_eq!(fx.branch("integration"), commit);
    assert_eq!(fx.state(), Some(fx.state_text(&landed, &landed, Some(&commit))));
    assert_eq!(publish(&git, &refs(), ACTOR).unwrap(), PublishAnswer::Published { origin: commit.clone() });
    assert_eq!(fx.remote.read_ref("refs/heads/main").unwrap(), Some(commit));
}

#[test]
#[ignore = "SIGKILL subprocess entry point; run by the kill cases through test_child"]
fn commit_worker() {
    let git = Git::new(PathBuf::from(std::env::var_os("MORTAR_TEST_FOLDER").unwrap()));
    let answer = commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR);
    panic!("the kill shim returned without killing the worker: {answer:?}");
}
