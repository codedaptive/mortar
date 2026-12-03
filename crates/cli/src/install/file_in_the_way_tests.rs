use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::file_in_the_way;

/// A case: its name, what stands where (true for a folder), and the path expected back.
type Case<'a> = (&'a str, &'a [(&'a str, bool)], Option<&'a str>);

#[test]
fn first_standing_ancestor_is_a_file_or_folder() {
    let cases: &[Case] = &[
        (
            "state is a file",
            &[("/", true), ("/h", true), ("/h/.local", true), ("/h/.local/state", false)],
            Some("/h/.local/state"),
        ),
        (
            "local is a file",
            &[("/", true), ("/h", true), ("/h/.local", false)],
            Some("/h/.local"),
        ),
        ("dir is a file", &[("/h/.local/state/ccwuji", false)], Some("/h/.local/state/ccwuji")),
        (
            "dir missing with folder ancestors",
            &[("/", true), ("/h", true), ("/h/.local", true), ("/h/.local/state", true)],
            None,
        ),
        ("dir is a folder", &[("/h/.local/state/ccwuji", true)], None),
        ("nothing stands", &[], None),
        ("home is a folder and an unrelated file exists", &[("/h", true), ("/x", false)], None),
    ];

    for (name, entries, expected) in cases {
        let kinds: HashMap<PathBuf, bool> = entries.iter().map(|(path, is_folder)| (PathBuf::from(path), *is_folder)).collect();
        assert_eq!(
            file_in_the_way(Path::new("/h/.local/state/ccwuji"), &|path| kinds.get(path).copied()),
            expected.map(PathBuf::from),
            "{name}"
        );
    }
}
