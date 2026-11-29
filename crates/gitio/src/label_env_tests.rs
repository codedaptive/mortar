use crate::label_env::label_env;
use crate::OperationLabel;
use std::ffi::OsString;

fn label(name: &str, value: &str) -> OperationLabel {
    OperationLabel { name: name.into(), value: value.into() }
}

#[test]
fn allowed_labels_give_one_entry_and_others_are_refused_naming_the_name() {
    let long = "A".repeat(65);
    let longest = "A".repeat(64);
    let rows: [(&str, &str, bool); 20] = [
        ("MORTAR_OP", "op-123", true),
        ("MORTAR_OP", "", true),
        (longest.as_str(), "x", true),
        ("A1_B", "x", true),
        ("mortar_op", "x", false),
        ("1ABC", "x", false),
        ("", "x", false),
        (long.as_str(), "x", false),
        ("_ABC", "x", false),
        ("MORTAR-OP", "x", false),
        ("GIT_X", "x", false),
        ("CCVCSLIB_X", "x", false),
        ("LD_X", "x", false),
        ("DYLD_X", "x", false),
        ("PATH", "x", false),
        ("HOME", "x", false),
        ("BASH_ENV", "x", false),
        ("MORTAR_OP", "a\nb", false),
        ("MORTAR_OP", "a\rb", false),
        ("MORTAR_OP", "a\0b", false),
    ];
    for (name, value, allowed) in rows {
        let result = label_env(Some(&label(name, value)));
        if allowed {
            let want: Vec<(OsString, OsString)> = vec![(name.into(), value.into())];
            assert_eq!(result.unwrap(), want, "{name:?} {value:?}");
        } else {
            let err = result.unwrap_err();
            assert_eq!(err.code, None, "{name:?} {value:?}");
            assert!(err.stderr.contains(&format!("{name:?}")), "{name:?} {value:?}: {}", err.stderr);
        }
    }
    assert!(label_env(None).unwrap().is_empty());
}
