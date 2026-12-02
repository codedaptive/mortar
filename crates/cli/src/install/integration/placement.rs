//! Placement and repeat installs on an isolated PATH.

use std::env::consts::EXE_SUFFIX;
use std::ffi::OsString;
use std::fs;
// Unix only: Windows has no exec bit, and std reads a file's link count only on Unix
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};

use super::super::install_paths_for;
use super::support::{assert_report, executable, options, snapshot, Tree};

#[test]
fn fresh_install_copies_binary_under_its_one_name() {
    let tree = Tree::new();
    let report = tree.install(&options());
    assert_report(&report, 0, "installed");
    let bin = tree.env.home.join(".local/bin");
    let binary = install_paths_for(&tree.env.home).ccwuji;
    let meta = fs::symlink_metadata(&binary).unwrap();
    assert!(meta.file_type().is_file());
    // Unix only: Windows has no exec bit
    #[cfg(unix)]
    assert_eq!(meta.permissions().mode() & 0o777, 0o755);
    // Unix only: std reads a file's link count only on Unix
    #[cfg(unix)]
    assert_eq!(meta.nlink(), 1);
    assert_eq!(fs::read(&binary).unwrap(), fs::read(tree.env.exe.as_ref().unwrap()).unwrap());
    // One name (SPEC-cli 07): the binary is the only thing placed in `~/.local/bin`.
    let placed: Vec<_> = fs::read_dir(&bin).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(placed, [OsString::from(format!("ccwuji{EXE_SUFFIX}"))]);
    assert!(tree.env.home.join(".local/state/ccwuji/install.json").is_file());
    assert!(!tree.env.home.join(".config").exists());
}

#[test]
fn repeat_install_is_unchanged() {
    let tree = Tree::new();
    assert_report(&tree.install(&options()), 0, "installed");
    let before = snapshot(&tree.env.home);
    assert_report(&tree.install(&options()), 0, "already-installed");
    assert_eq!(snapshot(&tree.env.home), before);
}

#[test]
fn prefix_binary_on_path_is_not_placed_and_needs_nothing_more() {
    let mut tree = Tree::new();
    let bin = tree.env.prefixes[0].join("bin");
    let exe = bin.join(format!("ccwuji{EXE_SUFFIX}"));
    executable(&exe, &fs::read(tree.env.exe.as_ref().unwrap()).unwrap());
    tree.env.exe = Some(exe.clone());
    tree.path(&[&bin]);
    let report = tree.install(&options());
    assert_eq!(report.exit as i32, 0, "{report:?}");
    assert!(!tree.env.home.join(".local/bin").exists());
    assert_eq!(report.next, "ccwuji init, in the repository Wuji is to keep");
}

#[test]
fn no_place_skips_copy_for_non_prefix_binary() {
    let tree = Tree::new();
    let mut opts = options();
    opts.no_place = true;
    let report = tree.install(&opts);
    assert_eq!(report.exit as i32, 0);
    assert!(!install_paths_for(&tree.env.home).ccwuji.exists());
}

#[test]
fn skipped_placement_without_ccwuji_on_path_says_how() {
    let tree = Tree::new();
    let mut opts = options();
    opts.no_place = true;
    let report = tree.install(&opts);
    assert_eq!(report.exit as i32, 0);
    assert!(!tree.env.home.join(".local/bin").exists());
    assert!(report.lines.iter().any(|line| line.starts_with("not on PATH")), "{report:?}");
    assert!(report.next.contains("PATH"), "{report:?}");
    assert!(report.next.contains(tree.root.join("source").to_str().unwrap()), "{report:?}");
}
