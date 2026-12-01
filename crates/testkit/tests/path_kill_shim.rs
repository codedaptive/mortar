// Unix only: the PATH kill shims are #!/bin/sh scripts run as `git` (Windows runs only git.exe)
// and the kill is read as a Unix signal.
#![cfg(unix)]

use std::io::Write;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use testkit::{raw_git, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint, RawGitOpts, TestRepo};
use testkit::write_git_path_verb_kill_shim;

#[test]
fn path_kill_shim_stops_at_the_selected_ref_update() {
    for (point, expected) in [
        (KillPoint::Before, [true, false, false]),
        (KillPoint::After, [true, true, false]),
    ] {
        let repo = TestRepo::new().unwrap();
        let opts = RawGitOpts::default();
        raw_git(&repo.path, &["commit", "--allow-empty", "-m", "fixture"], &opts);
        let head = raw_git(&repo.path, &["rev-parse", "HEAD"], &opts);
        let oid = String::from_utf8(head.stdout).unwrap().trim().to_owned();
        let shim_dir = tempfile::tempdir().unwrap();
        let shim = write_git_path_kill_shim(shim_dir.path(), 2, point).unwrap();
        assert_eq!(shim, shim_dir.path().join("git"));
        let path = std::env::join_paths(
            std::iter::once(shim_dir.path().to_path_buf())
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        ).unwrap();
        let mut worker = test_child("path_git_worker").unwrap();
        worker.env("PATH", path).env("TESTKIT_WORKER_REPO", &repo.path)
            .env("TESTKIT_COMMIT", &oid).env_remove("MORTAR_TEST_WORKER_PID");
        let output = run_with_kill_gate(&mut worker, &repo.path).unwrap();
        assert_eq!(output.status.signal(), Some(9), "{point:?}: {output:?}");
        for (name, exists) in ["r1", "r2", "r3"].into_iter().zip(expected) {
            let result = raw_git(&repo.path,
                &["for-each-ref", "--format=%(objectname)", &format!("refs/heads/{name}")], &opts);
            assert_eq!(String::from_utf8(result.stdout).unwrap().trim(),
                if exists { oid.as_str() } else { "" }, "{point:?} {name}");
        }
    }
}

#[test]
#[ignore = "subprocess entry point for path_kill_shim_stops_at_the_selected_ref_update"]
fn path_git_worker() {
    let repo = std::env::var_os("TESTKIT_WORKER_REPO").unwrap();
    let oid = std::env::var("TESTKIT_COMMIT").unwrap();
    // Plain Command with current_dir and no -C: the ccvcslib call shape the shim must recognise; raw_git passes -C.
    assert!(Command::new("git").current_dir(&repo).arg("--version").output().unwrap().status.success());
    for name in ["r1", "r2", "r3"] {
        let mut git = Command::new("git");
        // As ccvcslib does: a worker run inside a git hook must not act on the hook's repository.
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX",
            "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"] {
            git.env_remove(name);
        }
        git.current_dir(&repo).arg("update-ref");
        if name == "r2" {
            let mut child = git.args(["--stdin", "-z"]).stdin(Stdio::piped())
                .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(format!("update refs/heads/{name}\0{oid}\0\0").as_bytes()).unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success(), "{name}: {output:?}");
        } else {
            let output = git.args([&format!("refs/heads/{name}"), &oid]).output().unwrap();
            assert!(output.status.success(), "{name}: {output:?}");
        }
    }
}

#[test]
fn path_verb_kill_shim_counts_only_the_selected_verb() {
    for (verb, point, expected) in [
        ("rev-parse", KillPoint::Before, [true, true, true, false]),
        ("rev-parse", KillPoint::After, [true, true, true, false]),
        ("update-ref", KillPoint::Before, [true, true, false, false]),
        ("update-ref", KillPoint::After, [true, true, true, false]),
    ] {
        let repo = TestRepo::new().unwrap();
        let opts = RawGitOpts::default();
        raw_git(&repo.path, &["commit", "--allow-empty", "-m", "fixture"], &opts);
        let head = raw_git(&repo.path, &["rev-parse", "HEAD"], &opts);
        let oid = String::from_utf8(head.stdout).unwrap().trim().to_owned();
        let shim_dir = tempfile::tempdir().unwrap();
        assert_eq!(write_git_path_verb_kill_shim(shim_dir.path(), verb, 3, point).unwrap(),
            shim_dir.path().join("git"));
        let path = std::env::join_paths(
            std::iter::once(shim_dir.path().to_path_buf())
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        ).unwrap();
        let mut worker = test_child("path_git_verb_worker").unwrap();
        worker.env("PATH", path).env("TESTKIT_WORKER_REPO", &repo.path)
            .env("TESTKIT_COMMIT", &oid).env_remove("MORTAR_TEST_WORKER_PID");
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX",
            "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"] {
            worker.env_remove(name);
        }
        let output = run_with_kill_gate(&mut worker, &repo.path).unwrap();
        assert_eq!(output.status.signal(), Some(9), "{verb} {point:?}: {output:?}");
        for (name, exists) in ["r1", "rev-parse", "r2", "r3"].into_iter().zip(expected) {
            let result = raw_git(&repo.path,
                &["for-each-ref", "--format=%(objectname)", &format!("refs/heads/{name}")], &opts);
            assert_eq!(String::from_utf8(result.stdout).unwrap().trim(),
                if exists { oid.as_str() } else { "" }, "{verb} {point:?} {name}");
        }
    }
}

#[test]
#[ignore = "subprocess entry point for path_verb_kill_shim_counts_only_the_selected_verb"]
fn path_git_verb_worker() {
    let repo = std::env::var_os("TESTKIT_WORKER_REPO").unwrap();
    let oid = std::env::var("TESTKIT_COMMIT").unwrap();
    for (step, refs) in [
        (0, &["r1"][..]), (1, &["rev-parse", "r2"][..]), (2, &["r3"][..]),
    ] {
        let mut git = Command::new("git");
        git.current_dir(&repo);
        match step {
            0 => { git.args(["--no-pager", "-C"]).arg(&repo)
                .args(["--literal-pathspecs", "--git-dir", ".git", "--work-tree", "."]); }
            1 => { git.args(["-c", "alias.x=rev-parse"]); }
            _ => {}
        }
        let output = git.args(["rev-parse", "HEAD"]).output().unwrap();
        assert!(output.status.success(), "rev-parse {step}: {output:?}");
        if step == 0 {
            // The verb word as a plain argument of another verb: matching anywhere would count these.
            for word in ["rev-parse", "update-ref"] {
                let output = Command::new("git").current_dir(&repo)
                    .args(["check-ref-format", "--allow-onelevel", word]).output().unwrap();
                assert!(output.status.success(), "check-ref-format {word}: {output:?}");
            }
        }
        for name in refs {
            let output = Command::new("git").current_dir(&repo)
                .args(["update-ref", &format!("refs/heads/{name}"), &oid]).output().unwrap();
            assert!(output.status.success(), "update-ref {name}: {output:?}");
        }
    }
}
