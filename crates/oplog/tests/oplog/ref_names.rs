//! Apply checks ref names with git check-ref-format before it writes an intent: joins apply's pre-intent ref
//! validation, real git grammar and durable-log absence.

use crate::support::{operation, refs, Fixture};
use oplog::{apply, oplog_path, read_op_log, OplogError};
use testkit::{raw_git_output, RawGitOpts};

#[test]
fn apply_refuses_a_name_outside_refs_before_writing_an_intent() {
    let f = Fixture::new();
    // git check-ref-format accepts this spelling, but it is outside show-ref's readable namespace.
    let accepted = raw_git_output(&f.repo.path, &["check-ref-format", "heads/not-a-full-ref"], &RawGitOpts::default());
    assert_eq!(accepted.status.code(), Some(0));
    assert_bad_name(&f, "heads/not-a-full-ref");
    assert!(!f.common.join("heads/not-a-full-ref").exists());
}

#[test]
fn apply_refuses_a_name_git_check_ref_format_rejects_before_writing_an_intent() {
    let f = Fixture::new();
    let rejected = raw_git_output(&f.repo.path, &["check-ref-format", "refs/heads/bad..name"], &RawGitOpts::default());
    assert_eq!(rejected.status.code(), Some(1));
    assert_bad_name(&f, "refs/heads/bad..name");
}

fn assert_bad_name(f: &Fixture, name: &str) {
    let mut op = operation(&f.objects);
    // Include a valid move before the bad one; rejecting late must not move it or leave an intent.
    op.moves[1].refname = name.into();
    let before = refs(f);
    assert!(!oplog_path(&f.common).exists());
    match apply(&f.git, &f.common, &op).unwrap_err() {
        OplogError::BadMove { refname, reason } => {
            assert_eq!(refname, name);
            assert!(!reason.is_empty());
        }
        other => panic!("expected pre-intent BadMove for {name}: {other:?}"),
    }
    assert!(!oplog_path(&f.common).exists(), "invalid name wrote an intent");
    assert!(read_op_log(&f.common).unwrap().records.is_empty());
    assert_eq!(refs(f), before, "invalid name moved refs");
}
