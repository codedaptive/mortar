use crate::Version;

#[test]
fn floor_refusal_names_the_version_found_and_the_floor() {
    let apple = Version::parse(b"git version 2.45.4 (Apple Git-150)\n").unwrap();
    for (old, stderr) in [
        (apple, "git 2.45.4 found; mortar needs git 2.46 or newer"),
        (Version { major: 2, minor: 45, patch: 99 }, "git 2.45.99 found; mortar needs git 2.46 or newer"),
        (Version { major: 2, minor: 45, patch: 0 }, "git 2.45.0 found; mortar needs git 2.46 or newer"),
        (Version { major: 1, minor: 99, patch: 0 }, "git 1.99.0 found; mortar needs git 2.46 or newer"),
    ] {
        let err = old.floor_refusal();
        assert_eq!(err.code, None);
        assert!(err.args.is_empty());
        assert_eq!(err.stderr, stderr);
    }
}
