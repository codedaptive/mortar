//! Refusals that leave nothing written.

use std::fs;

use super::super::install_paths_for;
// Unix only: Windows does not enforce a read-only folder
#[cfg(unix)]
use super::support::deny_writes;
use super::support::{assert_report, executable, options, snapshot, Tree};

#[test]
fn a_file_where_the_state_folder_goes_is_refused_before_any_write() {
    let tree = Tree::new();
    fs::create_dir(tree.env.home.join(".claude")).unwrap();
    fs::create_dir(tree.env.home.join(".local")).unwrap();
    let state = tree.env.home.join(".local").join("state");
    fs::write(&state, b"not a directory").unwrap();
    let before = snapshot(&tree.env.home);
    let mut opts = options();
    opts.yes = true;
    let report = tree.install(&opts);
    assert_report(&report, 3, "refused");
    assert!(report.lines.iter().any(|line| line.contains(state.to_str().unwrap())), "{report:?}");
    assert_eq!(report.owner, Some(format!("whoever put {} there", state.display())));
    assert_eq!(snapshot(&tree.env.home), before);
}

#[test]
fn a_file_where_the_binary_folder_goes_is_refused_before_any_write() {
    let tree = Tree::new();
    fs::create_dir(tree.env.home.join(".local")).unwrap();
    let bin = tree.env.home.join(".local").join("bin");
    fs::write(&bin, b"not a directory").unwrap();
    let before = snapshot(&tree.env.home);
    let report = tree.install(&options());
    assert_report(&report, 3, "refused");
    assert!(report.lines.iter().any(|line| line.contains(bin.to_str().unwrap())), "{report:?}");
    assert_eq!(report.owner, Some(format!("whoever put {} there", bin.display())));
    assert_eq!(snapshot(&tree.env.home), before);
}

#[test]
fn a_file_where_a_skill_folder_goes_is_refused_before_any_write() {
    let tree = Tree::new();
    fs::create_dir(tree.env.home.join(".claude")).unwrap();
    let skills = tree.env.home.join(".claude").join("skills");
    fs::write(&skills, b"not a directory").unwrap();
    let before = snapshot(&tree.env.home);
    let mut opts = options();
    opts.yes = true;
    let report = tree.install(&opts);
    assert_report(&report, 3, "refused");
    assert!(report.lines.iter().any(|line| line.contains(skills.to_str().unwrap())), "{report:?}");
    assert_eq!(report.owner, Some(format!("whoever put {} there", skills.display())));
    assert_eq!(snapshot(&tree.env.home), before);
}

// Unix only: Windows does not enforce a read-only folder
#[cfg(unix)]
#[test]
fn a_state_folder_that_cannot_be_made_places_nothing() {
    let tree = Tree::new();
    fs::create_dir(tree.env.home.join(".claude")).unwrap();
    let state = tree.env.home.join(".local/state");
    fs::create_dir_all(&state).unwrap();
    let _restore = deny_writes(state.clone());
    let before = snapshot(&tree.env.home);
    let mut opts = options();
    opts.yes = true;
    let report = tree.install(&opts);
    assert_report(&report, 5, "failed");
    let state_dir = state.join("ccwuji");
    assert!(
        report.lines.iter().any(|line| line.contains("cannot make") && line.contains(state_dir.to_str().unwrap())),
        "{report:?}"
    );
    assert_eq!(snapshot(&tree.env.home), before);
    assert!(!tree.env.home.join(".local/bin").exists());
}

// Unix only: Windows does not enforce a read-only folder
#[cfg(unix)]
#[test]
fn failed_placement_leaves_no_record_or_state_folders() {
    let tree = Tree::new();
    let bin = tree.env.home.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    let _restore = deny_writes(bin);
    let before = snapshot(&tree.env.home);
    assert_report(&tree.install(&options()), 5, "failed");
    assert!(!tree.env.home.join(".local/state/ccwuji/install.json").exists());
    assert!(!tree.env.home.join(".local/state").exists());
    assert_eq!(snapshot(&tree.env.home), before);
}

#[test]
fn foreign_binary_refuses_without_writes() {
    let tree = Tree::new();
    executable(&install_paths_for(&tree.env.home).ccwuji, b"foreign ccwuji");
    let before = snapshot(&tree.env.home);
    assert_report(&tree.install(&options()), 3, "refused");
    assert_eq!(snapshot(&tree.env.home), before);
}

#[test]
fn foreign_skill_refuses_without_writes() {
    let tree = Tree::new();
    let skill = tree.env.home.join(".claude/skills/ccwuji/SKILL.md");
    fs::create_dir_all(skill.parent().unwrap()).unwrap();
    fs::write(&skill, b"someone else's skill").unwrap();
    let before = snapshot(&tree.env.home);
    let mut opts = options();
    opts.yes = true;
    assert_report(&tree.install(&opts), 3, "refused");
    assert_eq!(snapshot(&tree.env.home), before);
}
