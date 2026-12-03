use crate::strip_verbatim_prefix;
use std::path::{Path, PathBuf};

#[test]
fn strips_the_verbatim_prefix_from_disk_and_unc_paths_only() {
    let rows = [
        ("verbatim disk", r"\\?\C:\Users\runneradmin\AppData\Local\Temp\wuji-test-a", r"C:\Users\runneradmin\AppData\Local\Temp\wuji-test-a"),
        ("verbatim disk, lower-case drive", r"\\?\d:\work", r"d:\work"),
        ("verbatim disk root", r"\\?\C:\", r"C:\"),
        ("verbatim UNC", r"\\?\UNC\server\share\folder", r"\\server\share\folder"),
        ("verbatim volume has no plain spelling", r"\\?\Volume{0a1b2c3d-0000-0000-0000-000000000000}\x", r"\\?\Volume{0a1b2c3d-0000-0000-0000-000000000000}\x"),
        ("verbatim with no drive", r"\\?\server\x", r"\\?\server\x"),
        ("plain disk", r"C:\Users\runneradmin", r"C:\Users\runneradmin"),
        ("plain UNC", r"\\server\share", r"\\server\share"),
        ("device namespace", r"\\.\C:\x", r"\\.\C:\x"),
        ("unix", "/private/var/folders/x/wuji-test-a", "/private/var/folders/x/wuji-test-a"),
    ];
    for (name, input, expected) in rows {
        assert_eq!(strip_verbatim_prefix(Path::new(input)), PathBuf::from(expected), "{name}");
    }
}
