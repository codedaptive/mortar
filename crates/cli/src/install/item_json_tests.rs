//! item_json: one item as {"action","path","note"}, strings escaped, an absent path as "".

use std::path::PathBuf;

use super::{item_json, InstallItem};

fn item(action: &str, path: &str, note: &str) -> InstallItem {
    InstallItem { action: action.to_string(), path: PathBuf::from(path), to: None, note: note.to_string() }
}

#[test]
fn all_three_members_in_order() {
    assert_eq!(
        item_json(&item("not on PATH", "/h/.local/bin", "ccwuji cannot be found by name")),
        "{\"action\":\"not on PATH\",\"path\":\"/h/.local/bin\",\"note\":\"ccwuji cannot be found by name\"}"
    );
}

#[test]
fn an_empty_path_and_note_are_empty_strings() {
    assert_eq!(item_json(&item("gone", "", "")), "{\"action\":\"gone\",\"path\":\"\",\"note\":\"\"}");
}

#[test]
fn quotes_and_newlines_are_escaped() {
    assert_eq!(
        item_json(&item("left", "/h/\"q\"", "line\nbreak")),
        "{\"action\":\"left\",\"path\":\"/h/\\\"q\\\"\",\"note\":\"line\\nbreak\"}"
    );
}

#[test]
fn a_moved_item_carries_to_after_the_path() {
    let moved = InstallItem {
        action: "moved".to_string(),
        path: PathBuf::from("/h/.local/bin/ccwuji.exe"),
        to: Some(PathBuf::from("/tmp/ccwuji-uninstalled-7-0.exe")),
        note: "Windows does not delete a running program; delete it once this run ends".to_string(),
    };
    assert_eq!(
        item_json(&moved),
        "{\"action\":\"moved\",\"path\":\"/h/.local/bin/ccwuji.exe\",\"to\":\"/tmp/ccwuji-uninstalled-7-0.exe\",\
         \"note\":\"Windows does not delete a running program; delete it once this run ends\"}"
    );
}
