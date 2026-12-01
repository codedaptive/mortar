//! The guard hooks allow a move of origin or integration only under MORTAR_OP naming an open intent
//! with that move. apply/apply_protected -> real transaction hook; push_labelled with op_label -> real pre-push
//! hook; open_intent -> durable real log.
//! The apply and push runs happen in a test child that carries the caller's MORTAR_OP in its environment.
use crate::support::{operation, set_ref, Fixture};
use gitio::{Git, Oid, PushLease, PushOutcome, PushRef};
use oplog::{append_op_record, apply, apply_protected, close_record, intent_record, open_intent, op_label,
    oplog_path, read_op_log, ApplyOutcome, OpPhase, OpResult, OplogError, RefMove};
use std::{fs::{self, OpenOptions}, io::Write, path::{Path, PathBuf}, process::Command};
#[cfg(unix)] // an exec bit
use std::os::unix::fs::PermissionsExt;
use testkit::{raw_git, test_child, RawGitOpts};

#[test]
fn apply_and_protected_apply_show_their_op_id_to_the_transaction_hook_and_a_later_plain_move_shows_the_callers_mortar_op() {
    for protected in [false, true] {
        let f = Fixture::new();
        let trace = f.common.join("transaction.trace");
        write_hook(&f.common.join("hooks/reference-transaction"), b"#!/bin/sh\nset -eu\n# Observe the two transaction phases supported throughout our Git version range.\ncase \"$1\" in prepared|committed) ;; *) cat >/dev/null; exit 0;; esac\nprintf 'state:%s op:%s\\n' \"$1\" \"${MORTAR_OP-UNSET}\" >>\"$MORTAR_TEST_HOOK_TRACE\"\ncat >>\"$MORTAR_TEST_HOOK_TRACE\"\n");
        let mut child = test_child("attribution::apply_attribution_worker").unwrap();
        child.env("MORTAR_TEST_REPO", &f.repo.path)
            .env("MORTAR_TEST_OLD", f.objects[0].as_str())
            .env("MORTAR_TEST_NEW", f.objects[1].as_str())
            .env("MORTAR_TEST_FOREIGN", f.objects[2].as_str())
            .env("MORTAR_TEST_PROTECTED", if protected { "1" } else { "0" })
            .env("MORTAR_OP", "caller-original")
            .env("MORTAR_TEST_HOOK_TRACE", &trace);
        run_to_success(&mut child);
        let op = operation(&f.objects);
        let pair = format!("{} {} refs/mortar/a\n{} {} refs/mortar/b\n", f.objects[0], f.objects[1], f.objects[0], f.objects[1]);
        let contents = fs::read_to_string(&trace).unwrap();
        assert!(contents.starts_with(&format!("state:prepared op:integration-op-1\n{pair}state:committed op:integration-op-1\n{pair}")), "{contents}");
        assert_eq!(contents.matches("op:integration-op-1").count(), 2);
        assert_eq!(contents.matches("op:caller-original").count(), 2);
        assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), None);
        let records = read_op_log(&f.common).unwrap().records;
        assert_eq!(records.len(), 2); assert_eq!(records[1].result, Some(OpResult::Moved));
    }
}

#[test]
fn real_open_intent_log_reads_exact_moves_and_done_or_failed_closes_only_that_intent() {
    for failed in [false, true] {
        let f = Fixture::new();
        let op = operation(&f.objects);
        assert!(!oplog_path(&f.common).exists());
        assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), None);
        assert!(!oplog_path(&f.common).exists(), "lookup does not create a missing log");
        let intent = intent_record(&op);
        append_op_record(&f.common, &intent).unwrap();
        assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), Some(vec![
            RefMove { refname: "refs/mortar/a".into(), old: Some(f.objects[0].clone()), new: f.objects[1].clone() },
            RefMove { refname: "refs/mortar/b".into(), old: Some(f.objects[0].clone()), new: f.objects[1].clone() },
        ]));
        assert_eq!(open_intent(&f.common, "absent-op").unwrap(), None);
        let mut other = op.clone(); other.op_id = "other-open".into(); other.key = "other-key".into();
        append_op_record(&f.common, &intent_record(&other)).unwrap();
        let (phase, result) = if failed {
            (OpPhase::Failed, OpResult::Stale { refname: "refs/mortar/a".into(), actual: Some(f.objects[2].clone()) })
        } else { (OpPhase::Done, OpResult::Moved) };
        append_op_record(&f.common, &close_record(&intent, phase, result, 101)).unwrap();
        assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), None);
        assert_eq!(open_intent(&f.common, "other-open").unwrap(), Some(other.moves));
    }
}

#[test]
fn torn_tail_does_not_hide_an_earlier_complete_intent_and_append_after_it_remains_readable() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    append_op_record(&f.common, &intent_record(&op)).unwrap();
    let path = oplog_path(&f.common);
    OpenOptions::new().append(true).open(&path).unwrap().write_all(b"{\"op_id\":\"torn").unwrap();
    let bytes = fs::read(&path).unwrap();
    assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), Some(op.moves.clone()));
    assert_eq!(open_intent(&f.common, "torn").unwrap(), None);
    assert_eq!(fs::read(&path).unwrap(), bytes, "lookup must not repair or truncate the log");
    let mut second = op.clone(); second.op_id = "later-open".into(); second.key = "later-key".into();
    append_op_record(&f.common, &intent_record(&second)).unwrap();
    assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), Some(op.moves));
    assert_eq!(open_intent(&f.common, &second.op_id).unwrap(), Some(second.moves));
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2); assert_eq!(log.torn_lines.len(), 1);
}

#[test]
fn unreadable_log_path_is_a_typed_io_error_naming_the_actual_path() {
    let f = Fixture::new();
    let path = oplog_path(&f.common);
    fs::create_dir_all(&path).unwrap(); // Deterministic failure even when the test user can bypass permissions.
    let OplogError::Io { path: actual, source } = open_intent(&f.common, "op").unwrap_err() else { panic!("expected Io") };
    assert_eq!(actual, path); assert_ne!(source.kind(), std::io::ErrorKind::NotFound);
    assert!(path.is_dir());
}

#[test]
fn push_labelled_inside_an_open_intent_carries_op_labels_id_to_pre_push_over_the_callers_mortar_op_and_the_closed_intent_is_not_open() {
    let f = Fixture::new();
    let remote = f.repo.path.join("remote.git");
    raw_git(&f.repo.path, &["init", "--bare", remote.to_str().unwrap()], &RawGitOpts::default());
    let trace = f.common.join("pre-push.trace");
    write_hook(&f.common.join("hooks/pre-push"), b"#!/bin/sh\nset -eu\nprintf 'op:%s\\n' \"${MORTAR_OP-UNSET}\" >\"$MORTAR_TEST_PUSH_TRACE\"\ncat >>\"$MORTAR_TEST_PUSH_TRACE\"\n");
    let mut op = operation(&f.objects); op.op_id = "local-push-op".into(); op.key = "local-push-key".into();
    op.moves = vec![RefMove { refname: "refs/mortar/pushed".into(), old: None, new: f.objects[0].clone() }];
    let intent = intent_record(&op); append_op_record(&f.common, &intent).unwrap();
    assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), Some(op.moves.clone()));
    let mut child = test_child("attribution::push_attribution_worker").unwrap();
    child.env("MORTAR_TEST_REPO", &f.repo.path)
        .env("MORTAR_TEST_REMOTE", &remote)
        .env("MORTAR_OP", "caller-original")
        .env("MORTAR_TEST_PUSH_TRACE", &trace);
    run_to_success(&mut child);
    // pre-push stdin is `<local ref> <local oid> <remote ref> <remote oid>`; push_labelled's refspec is
    // `<oid>:refs/mortar/pushed`, so git names the local ref by that oid, and the remote ref is absent (zeros).
    assert_eq!(fs::read_to_string(&trace).unwrap(), format!("op:local-push-op\n{0} {0} refs/mortar/pushed {1}\n", f.objects[0], "0".repeat(40)));
    assert_eq!(Git::new(&remote).read_ref("refs/mortar/pushed").unwrap(), Some(f.objects[0].clone()));
    append_op_record(&f.common, &close_record(&intent, OpPhase::Done, OpResult::Moved, 102)).unwrap();
    assert_eq!(open_intent(&f.common, &op.op_id).unwrap(), None);
    assert_eq!(f.git.read_ref("refs/mortar/a").unwrap(), Some(f.objects[0].clone()));
}

/// Runs a worker child to its end and fails with its output unless it exited successfully.
fn run_to_success(child: &mut Command) {
    let output = child.output().unwrap();
    assert!(output.status.success(), "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

/// Writes a git hook script that git runs on every platform.
fn write_hook(path: &Path, script: &[u8]) {
    fs::write(path, script).unwrap();
    // Unix runs a hook only with its exec bit; Git for Windows runs a #!/bin/sh hook through its own sh without one.
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn worker_path(key: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(key).unwrap())
}

#[test]
#[ignore = "subprocess entry point run by the parent test, with the caller's MORTAR_OP in its environment"]
fn apply_attribution_worker() {
    let repo = worker_path("MORTAR_TEST_REPO");
    let objects = ["MORTAR_TEST_OLD", "MORTAR_TEST_NEW", "MORTAR_TEST_FOREIGN"]
        .map(|key| Oid::parse(&std::env::var(key).unwrap()).unwrap());
    let git = Git::new(&repo);
    let common = repo.join(".git");
    let answer = if std::env::var("MORTAR_TEST_PROTECTED").unwrap() == "1" {
        apply_protected(&git, &common, &operation(&objects), &[])
    } else {
        apply(&git, &common, &operation(&objects))
    }.unwrap();
    assert!(matches!(answer, ApplyOutcome::Done(_)));
    // A plain move after apply runs under the MORTAR_OP this process inherited.
    set_ref(&git, "refs/mortar/unattributed", &objects[2]);
}

#[test]
#[ignore = "subprocess entry point run by the parent test, with the caller's MORTAR_OP in its environment"]
fn push_attribution_worker() {
    let remote = worker_path("MORTAR_TEST_REMOTE");
    let git = Git::new(worker_path("MORTAR_TEST_REPO"));
    let pushed = PushRef { refname: "refs/mortar/pushed".into(), new: git.read_ref("refs/mortar/a").unwrap(), lease: PushLease::Unleased };
    assert_eq!(git.push_labelled(remote.to_str().unwrap(), &[pushed], Some(&op_label("local-push-op"))).unwrap(),
        vec![PushOutcome::Pushed]);
}
