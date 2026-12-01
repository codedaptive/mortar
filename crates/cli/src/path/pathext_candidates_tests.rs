//! pathext_candidates: the names tried in one PATH entry, by SPEC-platforms On Windows 5. Expected lists are
//! written out from the spec's rule. Pure: no file is read.

use std::ffi::OsStr;

use super::pathext_candidates;

#[test]
fn pathext_candidates_follow_the_spec_rule() {
    let default = vec!["mr.COM", "mr.EXE", "mr.BAT", "mr.CMD"];
    let rows: Vec<(&str, Option<&str>, Vec<&str>)> = vec![
        ("mr", None, default.clone()),
        ("mr", Some(""), default.clone()),
        ("mr", Some(";;"), default.clone()),
        ("mr", Some(".EXE;.CMD"), vec!["mr.EXE", "mr.CMD"]),
        ("mr", Some(".exe;;.Cmd"), vec!["mr.exe", "mr.Cmd"]),
        ("mr.exe", Some(".COM;.EXE"), vec!["mr.exe"]),
        ("mr.EXE", None, vec!["mr.EXE"]),
        ("mr.Bat", None, vec!["mr.Bat"]),
        ("mr.txt", Some(".EXE"), vec!["mr.txt.EXE"]),
        ("mr.cmd", Some(".EXE"), vec!["mr.cmd.EXE"]),
    ];
    for (name, pathext, expected) in rows {
        assert_eq!(
            pathext_candidates(name, pathext.map(OsStr::new)),
            expected,
            "name {name:?}, PATHEXT {pathext:?}"
        );
    }
}
