use crate::path_from_repo::path_from_repo;
use std::path::{Path, PathBuf};

#[test]
fn makes_the_path_absolute_against_the_repository() {
    let cases = [
        ("absolute", "/elsewhere/wt", "/elsewhere/wt"),
        ("relative name", "wt", "/repo/wt"),
        ("relative folders", "zones/a/wt", "/repo/zones/a/wt"),
        ("dot-dot kept as written", "../wt", "/repo/../wt"),
    ];
    for (name, path, expected) in cases {
        assert_eq!(path_from_repo(Path::new("/repo"), Path::new(path)), PathBuf::from(expected), "{name}");
    }
}
