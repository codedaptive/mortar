//! Each RenameError variant's text: what happened and what to do next.

use std::io::ErrorKind;
use std::path::PathBuf;

use super::RenameError;
use crate::locks::LockError;
use crate::store::OplogError;

#[test]
fn each_variant_reads_as_written() {
    let rows = [
        (
            RenameError::BothFolders { old: PathBuf::from("/r/.git/mortar"), new: PathBuf::from("/r/.git/wuji") },
            "both store folders are there: /r/.git/mortar and /r/.git/wuji; nothing changed; keep the one in use \
             and move the other out of the store by hand",
        ),
        (
            RenameError::FolderNotMoved { old: PathBuf::from("/r/.git/mortar") },
            "the old store folder /r/.git/mortar is not moved yet, so the refs were not moved; nothing changed; \
             run the folder step first",
        ),
        (
            RenameError::Io {
                path: PathBuf::from("/r/.git/mortar-join.json"),
                source: std::io::Error::new(ErrorKind::PermissionDenied, "denied here"),
            },
            "moving /r/.git/mortar-join.json failed: denied here; fix the cause and run again: each step \
             finishes what is left",
        ),
        (
            RenameError::Lock(LockError::Contended {
                path: PathBuf::from("/r/.git/wuji/locks/rename.lock"),
                removed_guards: Vec::new(),
            }),
            "the rename lock: /r/.git/wuji/locks/rename.lock changed hands repeatedly while acquiring; try again",
        ),
        (
            RenameError::Oplog(OplogError::UnknownOp { op_id: "op-1".into() }),
            "moving the old refs: cannot restore: op op-1 is not in the op log; find the op id with ccwuji log",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected);
    }
}
