//! oplog_path: the log sits in the `wuji` folder of the common dir.

use std::path::{Path, PathBuf};

use super::oplog_path;

#[test]
fn log_is_wuji_oplog_jsonl_under_common() {
    assert_eq!(
        oplog_path(Path::new("/repo/.git")),
        PathBuf::from("/repo/.git/wuji/oplog.jsonl")
    );
}

#[test]
fn relative_common_stays_relative() {
    assert_eq!(
        oplog_path(Path::new(".git")),
        PathBuf::from(".git/wuji/oplog.jsonl")
    );
}
