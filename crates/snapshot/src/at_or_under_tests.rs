use crate::at_or_under::at_or_under;
use std::path::{Path, PathBuf};

#[test]
fn at_or_under_matches_a_root_or_a_path_inside_it() {
    let rows: [(&str, &[&str], bool); 7] = [
        ("src", &["src"], true),
        ("src/a/b", &["src"], true),
        ("srcx/f", &["src"], false),
        ("root-file", &["src"], false),
        ("docs/x", &["src", "docs"], true),
        ("src", &["src/a"], false),
        ("src/f", &[], false),
    ];
    for (path, roots, expected) in rows {
        let roots: Vec<PathBuf> = roots.iter().map(PathBuf::from).collect();
        assert_eq!(at_or_under(Path::new(path), &roots), expected, "path {path:?}, roots {roots:?}");
    }
}
