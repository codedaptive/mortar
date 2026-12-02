//! path_warning_for: no line when the first `ccwuji` on PATH is this build once both paths are canonical (the same
//! path, or another one carrying the Wuji marker); the other-ccwuji line, naming that `ccwuji` as PATH gave it, when
//! it is not or either path will not canonicalize; the no-ccwuji line when there is none; nothing when this binary's
//! path is unknown. `canonical` is a fake over a map; `has_marker` a fake over a list of canonical paths.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::path_warning_for;

const THIS: &str = "/b/target/debug/ccwuji";

fn canonical_from(pairs: &[(&str, &str)]) -> impl Fn(&Path) -> Option<PathBuf> {
    let map: HashMap<PathBuf, PathBuf> =
        pairs.iter().map(|(from, to)| (PathBuf::from(from), PathBuf::from(to))).collect();
    move |path| map.get(path).cloned()
}

fn warning_with(
    this: Option<&str>,
    first: Option<&str>,
    pairs: &[(&str, &str)],
    marked: &[&str],
) -> Option<String> {
    let marked: Vec<PathBuf> = marked.iter().map(PathBuf::from).collect();
    let has_marker = move |path: &Path| marked.iter().any(|m| m == path);
    path_warning_for(this.map(Path::new), first.map(Path::new), &canonical_from(pairs), &has_marker)
}

fn warning_for(this: Option<&str>, first: Option<&str>, pairs: &[(&str, &str)]) -> Option<String> {
    warning_with(this, first, pairs, &[])
}

#[test]
fn a_copied_wuji_elsewhere_carrying_the_marker_gives_no_warning() {
    let pairs = [(THIS, THIS), ("/home/u/.cargo/bin/ccwuji", "/home/u/.cargo/bin/ccwuji")];
    let first = "/home/u/.cargo/bin/ccwuji";
    assert_eq!(warning_with(Some(THIS), Some(first), &pairs, &[first]), None);
}

#[test]
fn the_marker_is_asked_of_the_canonical_candidate() {
    let pairs = [(THIS, THIS), ("/home/u/bin/ccwuji", "/opt/wuji/bin/ccwuji")];
    assert_eq!(warning_with(Some(THIS), Some("/home/u/bin/ccwuji"), &pairs, &["/opt/wuji/bin/ccwuji"]), None);
    assert_eq!(
        warning_with(Some(THIS), Some("/home/u/bin/ccwuji"), &pairs, &["/home/u/bin/ccwuji"]),
        Some(
            "the first ccwuji on PATH is /home/u/bin/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn a_foreign_ccwuji_near_this_build_warns() {
    let pairs = [(THIS, THIS), ("/b/target/ccwuji", "/b/target/ccwuji")];
    assert_eq!(
        warning_for(Some(THIS), Some("/b/target/ccwuji"), &pairs),
        Some(
            "the first ccwuji on PATH is /b/target/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn has_marker_false_warns() {
    let pairs = [(THIS, THIS), ("/opt/bin/ccwuji", "/opt/bin/ccwuji")];
    let never = |_: &Path| false;
    assert_eq!(
        path_warning_for(Some(Path::new(THIS)), Some(Path::new("/opt/bin/ccwuji")), &canonical_from(&pairs), &never),
        Some(
            "the first ccwuji on PATH is /opt/bin/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn equal_canonical_paths_never_ask_has_marker() {
    let pairs = [(THIS, THIS), ("/opt/bin/ccwuji", THIS)];
    let refuse = |path: &Path| -> bool { panic!("has_marker asked of {}", path.display()) };
    assert_eq!(
        path_warning_for(Some(Path::new(THIS)), Some(Path::new("/opt/bin/ccwuji")), &canonical_from(&pairs), &refuse),
        None
    );
}

#[test]
fn a_foreign_ccwuji_elsewhere_warns_naming_it() {
    let pairs = [(THIS, THIS), ("/usr/local/bin/ccwuji", "/usr/local/bin/ccwuji")];
    assert_eq!(
        warning_for(Some(THIS), Some("/usr/local/bin/ccwuji"), &pairs),
        Some(
            "the first ccwuji on PATH is /usr/local/bin/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn a_foreign_ccwuji_reached_through_a_link_is_named_as_path_gave_it() {
    let pairs = [(THIS, THIS), ("/home/u/bin/ccwuji", "/opt/other/tool")];
    assert_eq!(
        warning_for(Some(THIS), Some("/home/u/bin/ccwuji"), &pairs),
        Some(
            "the first ccwuji on PATH is /home/u/bin/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn a_ccwuji_that_will_not_canonicalize_warns() {
    let pairs = [(THIS, THIS)];
    assert_eq!(
        warning_for(Some(THIS), Some("/b/target/ccwuji"), &pairs),
        Some(
            "the first ccwuji on PATH is /b/target/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn this_binary_that_will_not_canonicalize_warns() {
    let pairs = [("/b/target/ccwuji", "/b/target/ccwuji")];
    assert_eq!(
        warning_for(Some(THIS), Some("/b/target/ccwuji"), &pairs),
        Some(
            "the first ccwuji on PATH is /b/target/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji"
                .to_string()
        )
    );
}

#[test]
fn no_ccwuji_on_path_gives_the_no_ccwuji_line() {
    let pairs = [(THIS, THIS)];
    assert_eq!(
        warning_for(Some(THIS), None, &pairs),
        Some("no ccwuji is on PATH: the guard hooks would find none; this binary is /b/target/debug/ccwuji".to_string())
    );
}

#[test]
fn no_path_for_this_binary_gives_no_warning() {
    let pairs = [("/usr/local/bin/ccwuji", "/usr/local/bin/ccwuji")];
    assert_eq!(warning_for(None, Some("/usr/local/bin/ccwuji"), &pairs), None);
    assert_eq!(warning_for(None, None, &pairs), None);
}

#[test]
fn a_symlinked_ccwuji_whose_canonical_path_is_this_binary_gives_no_warning() {
    let pairs = [(THIS, THIS), ("/usr/local/bin/ccwuji", THIS)];
    assert_eq!(warning_for(Some(THIS), Some("/usr/local/bin/ccwuji"), &pairs), None);
}
