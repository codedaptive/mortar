use std::path::{Path, PathBuf};

use crate::path_text::path_text;

#[test]
fn converts_path_to_text() {
    // Only the cfg(unix) block below adds a case.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut cases = vec![
        ("spaces", PathBuf::from("dir/a b.txt"), Some("dir/a b.txt")),
        ("leading dash", PathBuf::from("-x"), Some("-x")),
    ];
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        cases.push(("non UTF-8", PathBuf::from(OsStr::from_bytes(b"caf\xe9.txt")), None));
    }
    for (name, path, expected) in cases {
        let actual = path_text(Path::new(&path));
        match expected {
            Some(text) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), text, "{name}"),
            None => {
                let err = actual.expect_err(name);
                assert_eq!(err.code, None, "{name}");
                assert_eq!(err.args, Vec::<String>::new(), "{name}");
            }
        }
    }
}
