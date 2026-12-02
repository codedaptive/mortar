//! Recovery after a write fails after binary placement: every recovery names `ccwuji uninstall` (SPEC-cli 07).

// Unix only: Windows does not enforce a read-only folder
#![cfg(unix)]

use std::fs;
use super::super::{install_paths_for, uninstall_in};
use super::support::{assert_report, deny_writes, options, snapshot, RestorePermissions, Tree};

fn fail_skill_write(tree: &Tree) -> RestorePermissions {
    let dir = tree.env.home.join(".claude/skills/ccwuji");
    fs::create_dir_all(&dir).unwrap();
    deny_writes(dir)
}

#[test]
fn failed_install_names_recorded_placement_and_recovery() {
    let tree = Tree::new();
    let _restore = fail_skill_write(&tree);
    let mut opts = options(); opts.yes = true;
    let report = tree.install(&opts);
    assert_report(&report, 5, "failed");
    let binary = install_paths_for(&tree.env.home).ccwuji;
    assert!(report.lines.iter().any(|line| line.ends_with(binary.to_str().unwrap()) && line.contains("ccwuji uninstall")), "{report:?}");
    assert!(report.next.contains("repeat the same command") && report.next.contains("ccwuji uninstall"), "{report:?}");
}

#[test]
fn repeat_finishes_partial_install() {
    let tree = Tree::new();
    let restore = fail_skill_write(&tree);
    let mut opts = options(); opts.yes = true;
    assert_report(&tree.install(&opts), 5, "failed");
    drop(restore);
    assert_report(&tree.install(&opts), 0, "installed");
    assert!(tree.env.home.join(".claude/skills/ccwuji/SKILL.md").is_file());
}

#[test]
fn uninstall_removes_partial_install() {
    let tree = Tree::new();
    let restore = fail_skill_write(&tree);
    let before = snapshot(&tree.env.home);
    let mut opts = options(); opts.yes = true;
    assert_report(&tree.install(&opts), 5, "failed");
    drop(restore);
    assert_report(&uninstall_in(&tree.env.home), 0, "uninstalled");
    assert_eq!(snapshot(&tree.env.home), before);
}
