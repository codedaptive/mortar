//! saved_part: each saved path as `<change> <path>` and as a {"path","change"} object, in the order given.
//! Unit tests: SavedPath is a bare type.

use std::path::PathBuf;

use snapshot::{SavedChange, SavedPath};

use super::saved_part;
use crate::report::OutValue;

fn entry(path: &str, change: SavedChange) -> SavedPath {
    SavedPath { path: PathBuf::from(path), change }
}

#[test]
fn each_saved_path_is_a_line_and_an_object() {
    let rows = [
        ("nothing saved", Vec::new(), Vec::new(), Vec::new()),
        (
            "each change in the order given",
            vec![
                entry("src/a-new", SavedChange::Added),
                entry("src/file", SavedChange::Modified),
                entry("sub/keep", SavedChange::Deleted),
            ],
            vec!["added src/a-new", "modified src/file", "deleted sub/keep"],
            vec![
                r#"{"path":"src/a-new","change":"added"}"#,
                r#"{"path":"src/file","change":"modified"}"#,
                r#"{"path":"sub/keep","change":"deleted"}"#,
            ],
        ),
        (
            "a quote in a path is escaped in JSON only",
            vec![entry("say \"hi\".txt", SavedChange::Added)],
            vec!["added say \"hi\".txt"],
            vec![r#"{"path":"say \"hi\".txt","change":"added"}"#],
        ),
    ];
    for (name, saved, lines, items) in rows {
        let expected_lines: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
        let expected_items = OutValue::Raw(items.iter().map(|item| item.to_string()).collect());
        assert_eq!(saved_part(&saved), (expected_lines, expected_items), "{name}");
    }
}
