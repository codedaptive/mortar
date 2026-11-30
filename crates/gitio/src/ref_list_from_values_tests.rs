use ccvcslib::{RefValue, Revision};

use crate::ref_list_from_values::ref_list_from_values;

#[test]
fn converts_ref_values() {
    let cases = [
        (
            "ordered names including HEAD",
            vec![
                ("refs/heads/main", "0123456789abcdef0123456789abcdef01234567"),
                ("HEAD", "abcdef0123456789abcdef0123456789abcdef01"),
                ("refs/tags/v1", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
            ],
            Some(vec![
                ("0123456789abcdef0123456789abcdef01234567", "refs/heads/main"),
                ("abcdef0123456789abcdef0123456789abcdef01", "HEAD"),
                ("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef", "refs/tags/v1"),
            ]),
        ),
        ("empty", vec![], Some(vec![])),
        ("invalid id", vec![("refs/heads/bad", "not an id")], None),
    ];
    for (name, input, expected) in cases {
        let values = input.into_iter().map(|(name, id)| RefValue {
            name: name.into(),
            id: Revision(id.into()),
        }).collect();
        let actual = ref_list_from_values(values);
        match expected {
            Some(expected) => {
                let actual = actual.unwrap_or_else(|err| panic!("{name}: {err}"));
                let actual: Vec<_> = actual.iter().map(|(oid, name)| (oid.as_str(), name.as_str())).collect();
                assert_eq!(actual, expected, "{name}");
            }
            None => assert_eq!(actual.expect_err(name).code, None, "{name}"),
        }
    }
}
