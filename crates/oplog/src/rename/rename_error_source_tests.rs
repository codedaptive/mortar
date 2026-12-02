//! source(): the inner error for Io, Lock and Oplog; nothing for BothFolders and FolderNotMoved.

use std::error::Error;
use std::io::ErrorKind;
use std::path::PathBuf;

use super::RenameError;
use crate::locks::LockError;
use crate::store::OplogError;

#[test]
fn io_lock_and_oplog_expose_their_inner_error() {
    let io = RenameError::Io {
        path: PathBuf::from("/r/.git/mortar"),
        source: std::io::Error::new(ErrorKind::PermissionDenied, "denied here"),
    };
    let kind = io.source().and_then(|s| s.downcast_ref::<std::io::Error>()).map(std::io::Error::kind);
    assert_eq!(kind, Some(ErrorKind::PermissionDenied));
    let lock = RenameError::Lock(LockError::BadName("a/b".into()));
    let inner = lock.source().and_then(|s| s.downcast_ref::<LockError>());
    assert!(matches!(inner, Some(LockError::BadName(zone)) if zone == "a/b"));
    let oplog = RenameError::Oplog(OplogError::UnknownOp { op_id: "op-1".into() });
    let inner = oplog.source().and_then(|s| s.downcast_ref::<OplogError>());
    assert!(matches!(inner, Some(OplogError::UnknownOp { op_id }) if op_id == "op-1"));
}

#[test]
fn the_folder_refusals_have_no_source() {
    let rows = [
        RenameError::BothFolders { old: PathBuf::from("/r/.git/mortar"), new: PathBuf::from("/r/.git/wuji") },
        RenameError::FolderNotMoved { old: PathBuf::from("/r/.git/mortar") },
    ];
    for error in rows {
        assert!(error.source().is_none(), "{error:?}");
    }
}
