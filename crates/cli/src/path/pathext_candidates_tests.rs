//! pathext_candidates: the names tried in one PATH entry, by SPEC-platforms On Windows 5. Expected lists are
//! written out from the spec's rule. Pure: no file is read.

use std::ffi::OsStr;

use super::pathext_candidates;

#[test]
fn pathext_candidates_follow_the_spec_rule() {
    let default = vec!["ccwuji.COM", "ccwuji.EXE", "ccwuji.BAT", "ccwuji.CMD"];
    let rows: Vec<(&str, Option<&str>, Vec<&str>)> = vec![
        ("ccwuji", None, default.clone()),
        ("ccwuji", Some(""), default.clone()),
        ("ccwuji", Some(";;"), default.clone()),
        ("ccwuji", Some(".EXE;.CMD"), vec!["ccwuji.EXE", "ccwuji.CMD"]),
        ("ccwuji", Some(".exe;;.Cmd"), vec!["ccwuji.exe", "ccwuji.Cmd"]),
        ("ccwuji.exe", Some(".COM;.EXE"), vec!["ccwuji.exe"]),
        ("ccwuji.EXE", None, vec!["ccwuji.EXE"]),
        ("ccwuji.Bat", None, vec!["ccwuji.Bat"]),
        ("ccwuji.txt", Some(".EXE"), vec!["ccwuji.txt.EXE"]),
        ("ccwuji.cmd", Some(".EXE"), vec!["ccwuji.cmd.EXE"]),
    ];
    for (name, pathext, expected) in rows {
        assert_eq!(
            pathext_candidates(name, pathext.map(OsStr::new)),
            expected,
            "name {name:?}, PATHEXT {pathext:?}"
        );
    }
}
