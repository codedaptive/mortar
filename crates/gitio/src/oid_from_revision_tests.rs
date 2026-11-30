use ccvcslib::Revision;

use crate::oid_from_revision::oid_from_revision;

#[test]
fn converts_revision_to_oid() {
    let cases = [
        ("sha1", "0123456789abcdef0123456789abcdef01234567", Some("0123456789abcdef0123456789abcdef01234567")),
        ("sha256", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef", Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")),
        ("short", "abc", None),
        ("empty", "", None),
        ("uppercase", "0123456789ABCDEF0123456789ABCDEF01234567", None),
    ];
    for (name, input, expected) in cases {
        let actual = oid_from_revision(Revision(input.into()));
        match expected {
            Some(text) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")).as_str(), text, "{name}"),
            None => {
                let err = actual.expect_err(name);
                assert_eq!(err.code, None, "{name}");
                assert_eq!(err.args, Vec::<String>::new(), "{name}");
            }
        }
    }
}
