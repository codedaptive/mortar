//! HOME_VAR: the home folder's variable for the platform the test runs on (SPEC-platforms, "The home folder").

use super::HOME_VAR;

#[test]
fn home_var_names_the_platforms_variable() {
    let rows: &[(bool, &str)] = &[(true, "USERPROFILE"), (false, "HOME")];
    for (windows, expected) in rows {
        if *windows == cfg!(windows) {
            assert_eq!(HOME_VAR, *expected, "windows: {windows}");
        }
    }
}
