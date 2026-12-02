//! Uninstall moves the running installed executable aside on Windows.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::super::{content_hash, encode_record, install_paths_for, uninstall_in, RecordItem};
use super::support::Tree;
use crate::report::render_plain;

#[test]
fn uninstall_from_placed_binary_moves_running_executable_aside() {
    let tree = Tree::new();
    let paths = install_paths_for(&tree.env.home);
    fs::create_dir_all(&paths.bin_dir).unwrap();
    fs::create_dir_all(&paths.state_dir).unwrap();
    fs::copy(std::env::current_exe().unwrap(), &paths.ccwuji).unwrap();
    let bytes = fs::read(&paths.ccwuji).unwrap();
    let record = [RecordItem::File { path: paths.ccwuji.clone(), hash: content_hash(&bytes) }];
    fs::write(&paths.record, encode_record(&record).unwrap()).unwrap();

    let output = Command::new(&paths.ccwuji)
        .args(["--exact", "install::integration::running_binary::child_uninstalls", "--ignored", "--nocapture"])
        .env("WUJI_TEST_HOME", &tree.env.home)
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    let prefix = format!("moved {} to ", paths.ccwuji.display());
    let moved = stdout.lines().find_map(|line| line.strip_prefix(&prefix).and_then(|s| s.split_once(": ")))
        .map(|(path, note)| (PathBuf::from(path), note));
    if let Some((path, _)) = &moved {
        if path.parent() == Some(std::env::temp_dir().as_path())
            && path.file_name().and_then(|name| name.to_str()).is_some_and(|name| {
                name.starts_with("ccwuji-uninstalled-") && name.ends_with(".exe")
            }) && path.exists()
        {
            fs::remove_file(path).unwrap();
        }
    }
    assert!(output.status.success(), "{output:?}");
    assert!(!paths.ccwuji.exists());
    assert!(!paths.record.exists());
    let (moved, note) = moved.unwrap_or_else(|| panic!("no moved line in {stdout:?}"));
    assert_eq!(note, "Windows does not delete a running program; delete it once this run ends");
    assert_eq!(moved.parent(), Some(std::env::temp_dir().as_path()));
    let name = moved.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("ccwuji-uninstalled-") && name.ends_with(".exe"), "{name}");
}

#[test]
#[ignore]
fn child_uninstalls() {
    let Some(home) = std::env::var_os("WUJI_TEST_HOME") else { return };
    let report = uninstall_in(&PathBuf::from(home));
    println!("\n{}", render_plain(&report));
    assert_eq!(report.exit as i32, 0, "{report:?}");
}
