//! is_this_build: true for equal canonical paths, or different ones whose canonical candidate carries the marker;
//! false without the marker or when either path will not canonicalize; the marker is never asked when the canonical
//! paths are equal. `canonical` is a fake over a map; `has_marker` a fake over a list of canonical paths.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::is_this_build;

const THIS: &str = "/b/target/debug/ccwuji";

fn canonical_from(pairs: &[(&str, &str)]) -> impl Fn(&Path) -> Option<PathBuf> {
    let map: HashMap<PathBuf, PathBuf> =
        pairs.iter().map(|(from, to)| (PathBuf::from(from), PathBuf::from(to))).collect();
    move |path| map.get(path).cloned()
}

fn marked_by(marked: &[&str]) -> impl Fn(&Path) -> bool {
    let marked: Vec<PathBuf> = marked.iter().map(PathBuf::from).collect();
    move |path| marked.iter().any(|m| m == path)
}

fn refuse(path: &Path) -> bool {
    panic!("has_marker asked of {}", path.display())
}

#[test]
fn equal_canonical_paths_are_this_build_without_asking_the_marker() {
    let pairs = [(THIS, THIS), ("/usr/local/bin/ccwuji", THIS)];
    assert!(is_this_build(Path::new("/usr/local/bin/ccwuji"), Path::new(THIS), &canonical_from(&pairs), &refuse));
}

#[test]
fn the_same_path_given_twice_is_this_build_without_asking_the_marker() {
    let pairs = [(THIS, THIS)];
    assert!(is_this_build(Path::new(THIS), Path::new(THIS), &canonical_from(&pairs), &refuse));
}

#[test]
fn a_different_path_carrying_the_marker_is_this_build() {
    let pairs = [(THIS, THIS), ("/home/u/.cargo/bin/ccwuji", "/home/u/.cargo/bin/ccwuji")];
    let marked = marked_by(&["/home/u/.cargo/bin/ccwuji"]);
    assert!(is_this_build(Path::new("/home/u/.cargo/bin/ccwuji"), Path::new(THIS), &canonical_from(&pairs), &marked));
}

#[test]
fn the_marker_is_asked_of_the_canonical_candidate() {
    let pairs = [(THIS, THIS), ("/home/u/bin/ccwuji", "/opt/wuji/bin/ccwuji")];
    let canonical = canonical_from(&pairs);
    let candidate = Path::new("/home/u/bin/ccwuji");
    assert!(is_this_build(candidate, Path::new(THIS), &canonical, &marked_by(&["/opt/wuji/bin/ccwuji"])));
    assert!(!is_this_build(candidate, Path::new(THIS), &canonical, &marked_by(&["/home/u/bin/ccwuji"])));
}

#[test]
fn a_different_path_without_the_marker_is_not_this_build() {
    let pairs = [(THIS, THIS), ("/usr/local/bin/ccwuji", "/usr/local/bin/ccwuji")];
    let candidate = Path::new("/usr/local/bin/ccwuji");
    assert!(!is_this_build(candidate, Path::new(THIS), &canonical_from(&pairs), &marked_by(&[])));
}

#[test]
fn a_candidate_that_will_not_canonicalize_is_not_this_build() {
    let pairs = [(THIS, THIS)];
    let marked = marked_by(&["/b/target/ccwuji"]);
    assert!(!is_this_build(Path::new("/b/target/ccwuji"), Path::new(THIS), &canonical_from(&pairs), &marked));
}

#[test]
fn this_binary_that_will_not_canonicalize_is_not_this_build() {
    let pairs = [("/b/target/ccwuji", "/b/target/ccwuji")];
    let marked = marked_by(&["/b/target/ccwuji"]);
    assert!(!is_this_build(Path::new("/b/target/ccwuji"), Path::new(THIS), &canonical_from(&pairs), &marked));
}

#[test]
fn neither_path_canonicalizing_is_not_this_build() {
    assert!(!is_this_build(Path::new(THIS), Path::new(THIS), &canonical_from(&[]), &refuse));
}
