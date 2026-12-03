//! CLI restore's crash-repeat, unsaved-work and repeat-after-a-later-restore outcomes, and a crash-repeat refusing
//! work added after the kill.
//! The ccwuji binary runs as a child in a throwaway repository (testkit's TestRepo) with a zone
//! folder, a request folder and the config `ccwuji init` writes (zone core=src, floor 0, the default build dir),
//! reaching folders, snapshot, gitio and oplog below cli; the cli lane owns it. The crash cases kill
//! the worker (`run_restore_repeat_tests::restore_worker`, run by testkit's test_child) at testkit's PATH kill shim.

use std::fs;
// A signal and exec: the crash tests read the worker's kill signal, and the worker execs ccwuji.
#[cfg(unix)]
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use folders::{FolderSetup, SweepEstimate, SystemFreeDisk};
use gitio::{Git, Oid};
use oplog::KillPidProbe;
// A signal: only the crash tests, which read the killed restore's op-log phases, use it.
#[cfg(unix)]
use oplog::OpPhase;
use testkit::{raw_git, RawGitOpts, TestRepo};
// A signal: only the crash tests, which SIGKILL the worker at testkit's #!/bin/sh git shim, use these.
#[cfg(unix)]
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};
use crate::support::{OwnDir, CHILD_ENV};
// Exec: only the worker, which execs ccwuji, uses it.
#[cfg(unix)]
use crate::support::pass_testkit_real_git;

const REQUEST: &str = "refs/heads/req/core/task";

/// The request's snapshot ref, named by folders' own builder.
fn snap() -> String {
    folders::plan::snap_ref("core", "task").unwrap()
}

struct Fixture {
    repo: TestRepo,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    tmp: OwnDir,
    git: Git,
    common: PathBuf,
    request: PathBuf,
    checkpoint: String,
    later: String,
    branch_at_checkpoint: Oid,
    // A signal: read only by the crash tests, which SIGKILL the worker.
    #[cfg(unix)]
    snap_at_checkpoint: Oid,
    branch_saved: Oid,
    snap_saved: Oid,
}

impl Fixture {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let tmp = OwnDir::new();
        let git = Git::new(&repo.path);
        fs::create_dir_all(repo.path.join("src")).unwrap();
        fs::write(repo.path.join("src/file"), b"base\n").unwrap();
        raw_git(&repo.path, &["add", "-A"], &RawGitOpts::default());
        raw_git(&repo.path, &["commit", "-qm", "base"], &RawGitOpts::default());
        let base = git.rev_parse("HEAD").unwrap().unwrap();
        let common = git.common_dir().unwrap();
        let zone = repo.path.join("zone-folder");
        let request = repo.path.join("request-folder");
        let paths = vec!["src".to_string()];
        let setup = |path: &Path| FolderSetup {
            git: &git, path: path.into(), floor_bytes: 0,
            sweep: SweepEstimate { bytes: 0, reason: None }, disk: &SystemFreeDisk,
            pids: &KillPidProbe, actor: "fixture".into(),
        };
        oplog::recover(&git, &common).unwrap();
        folders::make_zone_folder(&setup(&zone), "core", &paths, Some(&base)).unwrap();
        oplog::recover(&git, &common).unwrap();
        folders::make_request_folder(&setup(&request), "core", "task", &paths).unwrap();
        let output = command(&repo.path, &tmp.0, &repo.path).args([
            "--actor", "harness", "init", "--origin", "main", "--integration", "integration", "--remote", "origin",
            "--zone", "core=src", "--floor-bytes", "0",
        ]).output().unwrap();
        assert!(output.status.success(), "init: {output:?}");
        fs::write(request.join("src/file"), b"checkpoint\n").unwrap();
        let output = command(&repo.path, &tmp.0, &request).args(["save", "Checkpoint"]).output().unwrap();
        assert!(output.status.success(), "checkpoint save: {output:?}");
        let checkpoint = oplog::read_op_log(&common).unwrap().records.last().unwrap().op_id.clone();
        let branch_at_checkpoint = git.read_ref(REQUEST).unwrap().unwrap();
        let snap_at_checkpoint = git.read_ref(&snap()).unwrap().unwrap();
        fs::write(request.join("src/file"), b"saved later\n").unwrap();
        let output = command(&repo.path, &tmp.0, &request).args(["save", "Later work"]).output().unwrap();
        assert!(output.status.success(), "later save: {output:?}");
        let later = oplog::read_op_log(&common).unwrap().records.last().unwrap().op_id.clone();
        let branch_saved = git.read_ref(REQUEST).unwrap().unwrap();
        let snap_saved = git.read_ref(&snap()).unwrap().unwrap();
        assert_ne!(branch_at_checkpoint, branch_saved);
        assert_ne!(snap_at_checkpoint, snap_saved);
        Self {
            repo, tmp, git, common, request, checkpoint, later, branch_at_checkpoint,
            #[cfg(unix)] snap_at_checkpoint,
            branch_saved, snap_saved,
        }
    }

    fn restore(&self) -> Output {
        command(&self.repo.path, &self.tmp.0, &self.request)
            .args(["--actor", "harness", "restore", &self.checkpoint, REQUEST, snap().as_str()]).output().unwrap()
    }
}

fn command(root: &Path, tmp: &Path, cwd: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command.current_dir(cwd).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", tmp)
        .env("TMP", tmp).env("TEMP", tmp)
        .env("CODETEAM_SESSION", "restore-test").stdin(Stdio::null());
    command
}

// A signal: the worker is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn repeat_after_ref_transaction_finishes_the_folder_move_once() {
    let fx = Fixture::new();
    let shimbin = fx.repo.path.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    // Restore's first update-ref is its own ref transaction; the worker dies after it, before the folder move.
    write_git_path_kill_shim(&shimbin, 1, KillPoint::After).unwrap();
    let mut worker = test_child("run_restore_repeat_tests::restore_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &fx.repo.path).env("WUJI_TEST_TMP", &fx.tmp.0)
        .env("WUJI_TEST_REQUEST", &fx.request)
        .env("WUJI_TEST_CHECKPOINT", &fx.checkpoint).env("WUJI_TEST_PATH", path_with_first(&shimbin));
    let killed = run_with_kill_gate(&mut worker, &fx.repo.path).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "worker: {killed:?}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_at_checkpoint.clone()));
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap_at_checkpoint.clone()));
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"saved later\n");
    let records = oplog::read_op_log(&fx.common).unwrap().records;
    let intent = records.iter().find(|r| r.kind == "restore" && r.phase == OpPhase::Intent).unwrap();
    let key = intent.key.clone();
    assert!(!records.iter().any(|r| r.key == key && r.phase == OpPhase::Done));
    let repeated = fx.restore();
    assert_eq!(repeated.status.code(), Some(0), "repeat stdout: {}\nstderr: {}", String::from_utf8_lossy(&repeated.stdout), String::from_utf8_lossy(&repeated.stderr));
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_at_checkpoint.clone()));
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"checkpoint\n");
    let records = oplog::read_op_log(&fx.common).unwrap().records;
    assert_eq!(records.iter().filter(|r| r.kind == "restore" && r.key == key && r.phase == OpPhase::Done).count(), 1);
}

/// A crash-repeat whose folder gained work after the kill refuses and moves nothing: before the folder move,
/// the repeat makes the saved check against the snapshot ref's old value, finds the new file unsaved, exits 3
/// with the unsaved-work report, and leaves the refs, the folder and the folder-move count as they were.
// A signal: the worker is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn crash_repeat_with_work_added_after_the_kill_refuses_and_moves_nothing() {
    let fx = Fixture::new();
    let shimbin = fx.repo.path.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    // Restore's first update-ref is its own ref transaction; the worker dies after it, before the folder move.
    write_git_path_kill_shim(&shimbin, 1, KillPoint::After).unwrap();
    let mut worker = test_child("run_restore_repeat_tests::restore_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &fx.repo.path).env("WUJI_TEST_TMP", &fx.tmp.0)
        .env("WUJI_TEST_REQUEST", &fx.request)
        .env("WUJI_TEST_CHECKPOINT", &fx.checkpoint).env("WUJI_TEST_PATH", path_with_first(&shimbin));
    let killed = run_with_kill_gate(&mut worker, &fx.repo.path).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "worker: {killed:?}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_at_checkpoint.clone()));
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap_at_checkpoint.clone()));
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"saved later\n");
    let records = oplog::read_op_log(&fx.common).unwrap().records;
    let intent = records.iter().find(|r| r.kind == "restore" && r.phase == OpPhase::Intent).unwrap();
    let key = intent.key.clone();
    assert!(!records.iter().any(|r| r.key == key && r.phase == OpPhase::Done));
    // A new file, not an edit to src/file: git's own folder move refuses to overwrite an edited tracked file, but
    // carries an untracked one over silently, so only the saved check can stop this repeat.
    fs::write(fx.request.join("src/added"), b"added after the kill\n").unwrap();
    let folder_moves = || oplog::read_op_log(&fx.common).unwrap().records.iter().filter(|r| r.kind == "folder-move").count();
    let moves_before = folder_moves();
    let repeated = fx.restore();
    let out = format!("{}{}", String::from_utf8_lossy(&repeated.stdout), String::from_utf8_lossy(&repeated.stderr));
    assert_eq!(repeated.status.code(), Some(3), "repeat: {out}");
    let path = fx.request.display().to_string();
    assert!(out.lines().any(|l| l.contains(&path) && l.contains("holds work that is not saved")), "repeat: {out}");
    assert!(out.contains("nothing was moved"), "repeat: {out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_at_checkpoint.clone()), "repeat: {out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap_at_checkpoint.clone()), "repeat: {out}");
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"saved later\n", "repeat: {out}");
    assert_eq!(fs::read(fx.request.join("src/added")).unwrap(), b"added after the kill\n", "repeat: {out}");
    assert_eq!(folder_moves(), moves_before, "repeat: {out}");
    // The refusal returns before oplog::restore runs, so this Done can only be recover's finish of the killed
    // intent: the repeat ran as a repeat, not as a first restore.
    let records = oplog::read_op_log(&fx.common).unwrap().records;
    assert_eq!(records.iter().filter(|r| r.kind == "restore" && r.key == key && r.phase == OpPhase::Done).count(), 1, "repeat: {out}");
}

/// A finished restore repeated after a later restore moved the same ref on moves nothing: the folder and
/// its refs stay at the later restore's value, no folder move is recorded, and the output says why.
#[test]
fn repeat_after_a_later_restore_leaves_the_folder_and_its_ref() {
    let fx = Fixture::new();
    let text = |o: &Output| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let first = fx.restore();
    assert_eq!(first.status.code(), Some(0), "R1: {}", text(&first));
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_at_checkpoint.clone()));
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"checkpoint\n");
    let later = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .args(["--actor", "harness", "restore", &fx.later, REQUEST, snap().as_str()]).output().unwrap();
    assert_eq!(later.status.code(), Some(0), "R2: {}", text(&later));
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_saved.clone()));
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap_saved.clone()));
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"saved later\n");
    let folder_moves = || oplog::read_op_log(&fx.common).unwrap().records.iter().filter(|r| r.kind == "folder-move").count();
    let moves_before = folder_moves();
    let repeated = fx.restore();
    let out = text(&repeated);
    assert_eq!(repeated.status.code(), Some(0), "repeat: {out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_saved.clone()), "repeat: {out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap_saved.clone()), "repeat: {out}");
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"saved later\n", "repeat: {out}");
    assert_eq!(folder_moves(), moves_before, "repeat: {out}");
    let path = fx.request.display().to_string();
    assert!(out.lines().any(|l| l.contains(&path) && l.contains("stays") && l.contains("moved on")), "repeat: {out}");
}

#[test]
fn first_restore_refuses_unsaved_work_without_moving_refs() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/file"), b"unsaved edit\n").unwrap();
    let output = fx.restore();
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.status.code(), Some(3), "{text}");
    assert!(text.lines().any(|line| line.contains(&fx.request.display().to_string()) && line.contains("holds work that is not saved")), "{text}");
    assert!(text.contains("nothing was moved"), "{text}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.branch_saved));
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap_saved));
    assert_eq!(fs::read(fx.request.join("src/file")).unwrap(), b"unsaved edit\n");
}

// Exec: the worker replaces itself with ccwuji (CommandExt::exec), which Windows lacks.
#[cfg(unix)]
#[test]
#[ignore = "worker execs ccwuji under the crash gate"]
fn restore_worker() {
    let root = PathBuf::from(std::env::var_os("WUJI_TEST_ROOT").unwrap());
    let tmp = PathBuf::from(std::env::var_os("WUJI_TEST_TMP").unwrap());
    let request = PathBuf::from(std::env::var_os("WUJI_TEST_REQUEST").unwrap());
    let checkpoint = std::env::var("WUJI_TEST_CHECKPOINT").unwrap();
    let mut ccwuji = command(&root, &tmp, &request);
    ccwuji.args(["--actor", "harness", "restore", &checkpoint, REQUEST, snap().as_str()])
        .env("PATH", std::env::var_os("WUJI_TEST_PATH").unwrap());
    for name in ["TESTKIT_GATE_RELEASE", "TESTKIT_GATE_ACK", "TESTKIT_GATE_ARMED"] {
        ccwuji.env(name, std::env::var_os(name).unwrap());
    }
    pass_testkit_real_git(&mut ccwuji);
    panic!("exec ccwuji: {}", ccwuji.exec());
}
