//! same_build: equal canonical paths, or a candidate whose bytes carry the Wuji marker; a path near this
//! binary counts for nothing. Pure: none of these paths exist.

use std::path::Path;

use super::same_build;

#[test]
fn equal_paths_are_the_same_build() {
    assert!(same_build(Path::new("/b/target/debug/ccwuji"), Path::new("/b/target/debug/ccwuji"), false));
}

#[test]
fn equal_paths_with_any_name_are_the_same_build() {
    assert!(same_build(Path::new("/opt/tools/wuji-dev"), Path::new("/opt/tools/wuji-dev"), false));
}

#[test]
fn a_copied_wuji_elsewhere_carrying_the_marker_is_the_same_build() {
    assert!(same_build(Path::new("/home/u/.cargo/bin/ccwuji"), Path::new("/b/target/debug/ccwuji"), true));
}

#[test]
fn another_path_without_the_marker_is_not_the_same_build() {
    assert!(!same_build(Path::new("/usr/local/bin/ccwuji"), Path::new("/b/target/debug/ccwuji"), false));
}

#[test]
fn another_ccwuji_near_this_binary_without_the_marker_is_not_the_same_build() {
    assert!(!same_build(Path::new("/b/target/ccwuji"), Path::new("/b/target/debug/ccwuji"), false));
}

#[test]
fn this_binary_near_another_ccwuji_without_the_marker_is_not_the_same_build() {
    assert!(!same_build(Path::new("/b/target/debug/ccwuji"), Path::new("/b/target/ccwuji"), false));
}

#[test]
fn another_ccwuji_near_this_binary_carrying_the_marker_is_the_same_build() {
    assert!(same_build(Path::new("/b/target/ccwuji"), Path::new("/b/target/debug/ccwuji"), true));
}
