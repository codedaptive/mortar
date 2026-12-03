use crate::saved_list::saved_list;
use crate::{SavedChange, SavedPath};
use gitio::PathKind::{File, Folder, Gitlink};
use std::path::PathBuf;

#[test]
fn saved_list_names_each_change_in_path_byte_order() {
    let entries = vec![
        (PathBuf::from("src/modified"), Some(File), Some(File)),
        (PathBuf::from("src/a/b"), None, Some(File)),
        (PathBuf::from("src/deleted"), Some(File), None),
        (PathBuf::from("src/a.b"), None, Some(File)),
        (PathBuf::from("sub"), Some(Gitlink), Some(Gitlink)),
        (PathBuf::from("lib"), Some(File), Some(Folder)),
        (PathBuf::from("gone"), None, None),
        (PathBuf::from("dir"), Some(Folder), Some(Folder)),
    ];
    assert_eq!(saved_list(entries), vec![
        SavedPath { path: PathBuf::from("lib"), change: SavedChange::Deleted },
        SavedPath { path: PathBuf::from("src/a.b"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/a/b"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/deleted"), change: SavedChange::Deleted },
        SavedPath { path: PathBuf::from("src/modified"), change: SavedChange::Modified },
        SavedPath { path: PathBuf::from("sub"), change: SavedChange::Modified },
    ]);
}
