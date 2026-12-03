use crate::saved_with_snapshot_from::saved_with_snapshot_from;
use crate::{RefusedFile, SaveOutcome, SavedChange, SavedPath, SavedWithSnapshot, SnapshotOutcome};
use gitio::Oid;
use oplog::ChangeId;
use std::path::PathBuf;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const WRITTEN: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SNAPSHOT_COMMIT: &str = "cccccccccccccccccccccccccccccccccccccccc";
const TREE: &str = "dddddddddddddddddddddddddddddddddddddddd";
const CHANGE_ID: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn big_file() -> RefusedFile {
    RefusedFile { path: PathBuf::from("assets/big.bin"), size: 9_000_000, cap: 5_242_880 }
}

fn snap() -> SnapshotOutcome {
    SnapshotOutcome {
        commit: oid(SNAPSHOT_COMMIT),
        tree: oid(TREE),
        written: true,
        refused: vec![big_file()],
        formatted: None,
    }
}

#[test]
fn written_save_carries_its_commit_and_change_id() {
    assert_eq!(
        saved_with_snapshot_from(
            snap(),
            oid(WRITTEN),
            true,
            Some(ChangeId::parse(CHANGE_ID).unwrap()),
            vec![SavedPath { path: PathBuf::from("src/lib.rs"), change: SavedChange::Modified }],
        ),
        SavedWithSnapshot {
            outcome: SaveOutcome {
                commit: oid("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
                tree: oid("dddddddddddddddddddddddddddddddddddddddd"),
                written: true,
                change_id: Some(ChangeId::parse("kkkkllllmmmmnnnnooooppppqqqqrrrr").unwrap()),
                refused: vec![RefusedFile {
                    path: PathBuf::from("assets/big.bin"),
                    size: 9_000_000,
                    cap: 5_242_880
                }],
                saved: vec![SavedPath { path: PathBuf::from("src/lib.rs"), change: SavedChange::Modified }],
            },
        }
    );
}

#[test]
fn an_empty_refused_list_passes_through_empty() {
    let snap = SnapshotOutcome { refused: vec![], ..snap() };
    assert_eq!(
        saved_with_snapshot_from(snap, oid(HEAD), false, None, vec![]),
        SavedWithSnapshot {
            outcome: SaveOutcome {
                commit: oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                tree: oid("dddddddddddddddddddddddddddddddddddddddd"),
                written: false,
                change_id: None,
                refused: vec![],
                saved: vec![],
            },
        }
    );
}
