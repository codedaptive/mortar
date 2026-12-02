//! dir_position: the index of the first PATH entry equal to the folder, or None (SPEC-platforms "Install and
//! uninstall on Windows": the PATH note ignores a trailing separator, and case on Windows).

use std::path::{Path, PathBuf};

use super::dir_position;

const BIN: &str = "/home/ana/.local/bin";

/// (case, folder, PATH's entries, ignore_case, expected index).
type Row = (&'static str, &'static str, &'static [&'static str], bool, Option<usize>);

#[test]
fn dir_position_finds_the_first_equal_entry() {
    let rows: [Row; 10] = [
        ("first equal entry", BIN, &["/usr/bin", BIN, "/bin", BIN], false, Some(1)),
        ("first entry", "/usr/bin", &["/usr/bin", BIN], false, Some(0)),
        ("trailing separator", BIN, &["/sbin", "/home/ana/.local/bin/"], false, Some(1)),
        ("trailing separator, ignoring case", BIN, &["/sbin", "/home/ana/.local/bin/"], true, Some(1)),
        ("case differs", BIN, &["/usr/bin", "/HOME/Ana/.Local/BIN"], false, None),
        ("case differs, ignoring case", BIN, &["/usr/bin", "/HOME/Ana/.Local/BIN"], true, Some(1)),
        ("case and trailing separator differ, ignoring case", BIN, &["/HOME/ana/.local/Bin/"], true, Some(0)),
        ("no match", BIN, &["/usr/bin", "/home/ana/.local/bin/sub", "/home/ana/.local"], false, None),
        ("no match, ignoring case", BIN, &["/home/ana/.local/bin/sub", "/home/ana/.local"], true, None),
        ("empty PATH", BIN, &[], true, None),
    ];
    for (case, dir, path, ignore_case, expected) in rows {
        let entries: Vec<PathBuf> = path.iter().map(PathBuf::from).collect();
        assert_eq!(dir_position(Path::new(dir), &entries, ignore_case), expected, "{case}");
    }
}
