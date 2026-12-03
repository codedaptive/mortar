//! rename_error_report: both folders and mixed refs are refused (exit 3); a held lock is busy (exit 4); the other
//! refusals are failures (exit 5) naming what failed. The errors are built as data.

use std::io;
use std::path::PathBuf;

use gitio::Oid;
use oplog::{LockError, LockRecord, OplogError, RefMove, RenameError};

use super::rename_error_report;
use crate::report::{ExitCode, OutValue, Report};

fn failed(line: &str) -> Report {
    Report {
        verb: "log".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn each_rename_error_reads_as_the_exit_table_says() {
    let holder =
        LockRecord { pid: 4242, host: "build-7".to_string(), key: "rename-refs".to_string(), since: 1_763_100_000 };
    let rows = [
        (
            RenameError::BothFolders { old: PathBuf::from("/r/.git/mortar"), new: PathBuf::from("/r/.git/wuji") },
            Report {
                verb: "log".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "both store folders are there: /r/.git/mortar and /r/.git/wuji".to_string(),
                    "nothing changed".to_string(),
                ],
                owner: Some("this repository's Wuji store".to_string()),
                next: "keep the one in use and move the other out of the store by hand".to_string(),
                fields: vec![
                    ("old_folder".to_string(), OutValue::Text("/r/.git/mortar".to_string())),
                    ("new_folder".to_string(), OutValue::Text("/r/.git/wuji".to_string())),
                ],
            },
        ),
        (
            RenameError::Lock(LockError::Held {
                path: PathBuf::from("/r/.git/wuji/locks/rename.lock"),
                holder,
                removed_guards: Vec::new(),
            }),
            Report {
                verb: "log".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec![
                    "the lock /r/.git/wuji/locks/rename.lock is held by pid 4242 on build-7 for op rename-refs \
                     since 1763100000 (unix seconds); nothing ran"
                        .to_string(),
                ],
                owner: Some("pid 4242 on build-7".to_string()),
                next: "repeat the same command later".to_string(),
                fields: vec![
                    ("holder_pid".to_string(), OutValue::Number(4242)),
                    ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                    ("holder_key".to_string(), OutValue::Text("rename-refs".to_string())),
                    ("since".to_string(), OutValue::Number(1_763_100_000)),
                ],
            },
        ),
        (
            RenameError::FolderNotMoved { old: PathBuf::from("/r/.git/mortar") },
            failed(
                "the old store folder /r/.git/mortar is not moved yet, so the old refs were not moved; nothing changed",
            ),
        ),
        (
            RenameError::Io { path: PathBuf::from("/r/.git/mortar"), source: io::Error::other("permission denied") },
            failed("moving /r/.git/mortar to its new name failed: permission denied"),
        ),
        (
            RenameError::Oplog(OplogError::UnknownOp { op_id: "op-1".to_string() }),
            failed("moving the old refs: cannot restore: op op-1 is not in the op log; find the op id with ccwuji log"),
        ),
        (
            RenameError::Oplog(OplogError::Mixed {
                op_id: "op-7".to_string(),
                key: "rename-refs".to_string(),
                refs: ["refs/wuji/snap/core/a", "refs/wuji/snap/core/b"]
                    .into_iter()
                    .map(|refname| (RefMove {
                        refname: refname.to_string(),
                        old: None,
                        new: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
                    }, None))
                    .collect(),
            }),
            Report {
                verb: "log".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["op op-7 is open with its refs neither all moved nor all unmoved".to_string()],
                owner: None,
                next: "ask the operator to settle op op-7 on refs/wuji/snap/core/a (ccwuji log --ref refs/wuji/snap/core/a shows who moved it)".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    let mut failures = 0;
    for (error, expected) in rows {
        let actual = rename_error_report("log", &error);
        let label = format!("{error:?}");
        if std::panic::catch_unwind(|| {
            assert_eq!(actual, expected, "{label}");
        }).is_err() {
            failures += 1;
        }
    }
    assert_eq!(failures, 0, "rename error rows failed");
}
