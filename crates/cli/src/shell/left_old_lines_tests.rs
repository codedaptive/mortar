//! left_old_lines: one line per old file left, naming its path; none for none.

use std::path::PathBuf;

use super::left_old_lines;

#[test]
fn one_line_per_old_file_left() {
    let rows: [(Vec<PathBuf>, Vec<&str>); 3] = [
        (Vec::new(), Vec::new()),
        (
            vec![PathBuf::from("/r/.git/mortar-join.json")],
            vec!["left under its old name, beside a new-named one: /r/.git/mortar-join.json"],
        ),
        (
            vec![PathBuf::from("/r/.git/mortar-folder.json"), PathBuf::from("/r/.git/worktrees/a/mortar-join.json")],
            vec![
                "left under its old name, beside a new-named one: /r/.git/mortar-folder.json",
                "left under its old name, beside a new-named one: /r/.git/worktrees/a/mortar-join.json",
            ],
        ),
    ];
    for (paths, expected) in rows {
        assert_eq!(left_old_lines(&paths), expected, "{paths:?}");
    }
}
