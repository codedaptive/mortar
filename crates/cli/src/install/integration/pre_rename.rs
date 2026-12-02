//! An install made before the rename is not owned by the new install.

// Unix only: a symlink needs Developer Mode or admin on Windows
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;

use super::super::{install_paths_for, uninstall_in};
use super::support::{executable, options, snapshot, Tree};

#[test]
fn install_and_uninstall_leave_pre_rename_install_untouched() {
    let tree = Tree::new();
    let home = &tree.env.home;
    let old_binary = home.join(".local/bin/mortar");
    let old_link = home.join(".local/bin/mr");
    let old_record = home.join(".local/state/mortar/install.json");
    let old_skill = home.join(".claude/skills/mortar/SKILL.md");
    executable(&old_binary, &fs::read(tree.env.exe.as_ref().unwrap()).unwrap());
    symlink(&old_binary, &old_link).unwrap();
    for (path, bytes) in [(&old_record, b"old record".as_slice()), (&old_skill, b"old skill".as_slice())] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let before = snapshot(home);

    let mut opts = options();
    opts.yes = true;
    let report = tree.install(&opts);
    let binary = install_paths_for(home).ccwuji;
    let skill = home.join(".claude/skills/ccwuji/SKILL.md");
    let record = home.join(".local/state/ccwuji/install.json");
    assert!(binary.is_file(), "missing {}", binary.display());
    assert_eq!(report.exit as i32, 0, "{report:?}");
    assert!(fs::symlink_metadata(&binary).unwrap().file_type().is_file());
    assert_eq!(fs::read(&binary).unwrap(), fs::read(tree.env.exe.as_ref().unwrap()).unwrap());
    assert!(!fs::read(&skill).unwrap().is_empty());
    let record_bytes = fs::read_to_string(&record).unwrap();
    for path in [&old_binary, &old_link, &home.join(".local/state/mortar"), &home.join(".claude/skills/mortar")] {
        assert!(!record_bytes.contains(path.to_str().unwrap()), "old path in record: {}", path.display());
    }
    let installed = snapshot(home);
    for (path, entry) in &before {
        assert_eq!(installed.get(path), Some(entry), "changed {}", path.display());
    }

    let report = uninstall_in(home);
    assert_eq!(report.exit as i32, 0, "{report:?}");
    for path in [&binary, &skill, &record] {
        assert!(!path.exists(), "not removed: {}", path.display());
    }
    assert_eq!(snapshot(home), before);
}
