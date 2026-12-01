// Unix only: the first-call kill shim is a #!/bin/sh script run as `git` (Windows runs only
// git.exe) and the kill is read as a Unix signal.
#![cfg(unix)]

use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use testkit::{path_with_first, raw_git, run_with_kill_gate, test_child, write_git_path_first_call_kill_shim};
use testkit::{KillPoint, RawGitOpts, TestRepo};

/// The gate pattern a caller writes for an op log's done record of one kind.
const DONE_PATTERN: &str = r#""kind":"join-rebase".*"phase":"done""#;

#[test]
fn path_first_call_kill_shim_kills_the_first_call_after_the_gate_opens() {
    for (verb, point, expected) in [
        ("update-ref", KillPoint::Before, [true, false, false]),
        ("update-ref", KillPoint::After, [true, true, false]),
        ("branch", KillPoint::Before, [true, false, false]),
        ("branch", KillPoint::After, [true, true, false]),
    ] {
        let repo = TestRepo::new().unwrap();
        let opts = RawGitOpts::default();
        raw_git(&repo.path, &["commit", "--allow-empty", "-m", "fixture"], &opts);
        let head = raw_git(&repo.path, &["rev-parse", "HEAD"], &opts);
        let oid = String::from_utf8(head.stdout).unwrap().trim().to_owned();
        let shim_dir = tempfile::tempdir().unwrap();
        let gate_dir = tempfile::tempdir().unwrap();
        let gate = gate_dir.path().join("oplog.jsonl");
        assert_eq!(write_git_path_first_call_kill_shim(shim_dir.path(), &gate, DONE_PATTERN, point).unwrap(),
            shim_dir.path().join("git"));
        let mut worker = test_child("path_git_first_call_worker").unwrap();
        worker.env("PATH", path_with_first(shim_dir.path())).env("TESTKIT_WORKER_REPO", &repo.path)
            .env("TESTKIT_COMMIT", &oid).env("TESTKIT_GATE_LOG", &gate).env("TESTKIT_VERB", verb)
            .env_remove("MORTAR_TEST_WORKER_PID");
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX",
            "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"] {
            worker.env_remove(name);
        }
        let output = run_with_kill_gate(&mut worker, &repo.path).unwrap();
        assert_eq!(output.status.signal(), Some(9), "{verb} {point:?}: {output:?}");
        for (name, exists) in ["r1", "r2", "r3"].into_iter().zip(expected) {
            let result = raw_git(&repo.path,
                &["for-each-ref", "--format=%(objectname)", &format!("refs/heads/{name}")], &opts);
            assert_eq!(String::from_utf8(result.stdout).unwrap().trim(),
                if exists { oid.as_str() } else { "" }, "{verb} {point:?} {name}");
        }
    }
}

#[test]
#[ignore = "subprocess entry point for path_first_call_kill_shim_kills_the_first_call_after_the_gate_opens"]
fn path_git_first_call_worker() {
    let repo = std::env::var_os("TESTKIT_WORKER_REPO").unwrap();
    let oid = std::env::var("TESTKIT_COMMIT").unwrap();
    let gate = std::env::var_os("TESTKIT_GATE_LOG").unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("git").current_dir(&repo).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    };
    let append = |line: &str| {
        OpenOptions::new().create(true).append(true).open(&gate).unwrap().write_all(line.as_bytes()).unwrap();
    };
    // No gate file yet: closed.
    git(&["rev-parse", "HEAD"]);
    // A line that matches only part of the pattern leaves the gate closed.
    append("{\"kind\":\"join-rebase\",\"phase\":\"intent\"}\n");
    git(&["update-ref", "refs/heads/r1", &oid]);
    append("{\"kind\":\"join-rebase\",\"actor\":\"a\",\"phase\":\"done\"}\n");
    match std::env::var("TESTKIT_VERB").unwrap().as_str() {
        "branch" => git(&["branch", "r2", &oid]),
        _ => git(&["update-ref", "refs/heads/r2", &oid]),
    }
    git(&["update-ref", "refs/heads/r3", &oid]);
}
