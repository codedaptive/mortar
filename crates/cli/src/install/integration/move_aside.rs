//! Moving an uninstalling executable into a free temporary filename.

use std::fs;

use super::super::move_aside;
use super::support::Tree;

#[test]
fn move_aside_uses_first_free_name_and_preserves_source_on_error() {
    for (case, taken, destination, expected) in [
        ("free", 0, true, Some("ccwuji-uninstalled-42-0.exe")),
        ("two occupied", 2, true, Some("ccwuji-uninstalled-42-2.exe")),
        ("missing destination", 0, false, None),
    ] {
        let tree = Tree::new();
        let source = tree.root.join("running.exe");
        let temp = tree.root.join("temporary");
        fs::write(&source, b"running executable").unwrap();
        if destination {
            fs::create_dir(&temp).unwrap();
        }
        for n in 0..taken {
            fs::write(temp.join(format!("ccwuji-uninstalled-42-{n}.exe")), b"existing").unwrap();
        }
        let result = move_aside(&source, &temp, 42);
        match expected {
            Some(name) => {
                let path = result.unwrap_or_else(|error| panic!("{case}: {error}"));
                assert_eq!(path, temp.join(name), "{case}");
                assert_eq!(fs::read(path).unwrap(), b"running executable", "{case}");
                assert!(!source.exists(), "{case}");
            }
            None => {
                assert!(result.is_err(), "{case}: {result:?}");
                assert_eq!(fs::read(&source).unwrap(), b"running executable", "{case}");
            }
        }
        for n in 0..taken {
            assert_eq!(fs::read(temp.join(format!("ccwuji-uninstalled-42-{n}.exe"))).unwrap(), b"existing", "{case}");
        }
    }
}
