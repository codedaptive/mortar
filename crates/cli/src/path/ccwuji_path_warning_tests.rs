//! ccwuji_path_warning: no line when the first `ccwuji` on PATH is this build; else the line naming it, or saying
//! there is none, and naming this binary's path.

use std::path::Path;

use super::ccwuji_path_warning;

#[test]
fn the_first_ccwuji_being_this_build_gives_no_warning() {
    assert_eq!(
        ccwuji_path_warning(Some(Path::new("/usr/local/bin/ccwuji")), Path::new("/b/target/debug/ccwuji"), true),
        None
    );
}

#[test]
fn the_warning_names_the_first_ccwuji_or_says_there_is_none() {
    let cases = [
        (
            Some("/usr/local/bin/ccwuji"),
            "/b/target/debug/ccwuji",
            false,
            "the first ccwuji on PATH is /usr/local/bin/ccwuji, not Wuji: the guard hooks would run that program; \
             this binary is /b/target/debug/ccwuji",
        ),
        (
            None,
            "/b/target/debug/ccwuji",
            false,
            "no ccwuji is on PATH: the guard hooks would find none; this binary is /b/target/debug/ccwuji",
        ),
        (
            None,
            "/opt/wuji/bin/ccwuji",
            true,
            "no ccwuji is on PATH: the guard hooks would find none; this binary is /opt/wuji/bin/ccwuji",
        ),
    ];
    for (first, this, same, expected) in cases {
        assert_eq!(
            ccwuji_path_warning(first.map(Path::new), Path::new(this), same),
            Some(expected.to_string()),
            "{first:?} {this} {same}"
        );
    }
}
