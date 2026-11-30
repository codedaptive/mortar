use ccvcslib::OperationLabel as VcsOperationLabel;

use crate::label_for_vcs::label_for_vcs;
use crate::OperationLabel;

#[test]
fn converts_labels() {
    let cases = [
        ("no label", None, None),
        ("a label", Some(("MORTAR_OP", "op-123")), Some(("MORTAR_OP", "op-123"))),
        ("an empty value", Some(("MORTAR_OP", "")), Some(("MORTAR_OP", ""))),
        ("a name ccvcslib refuses passes as given", Some(("GIT_DIR", "x")), Some(("GIT_DIR", "x"))),
    ];
    for (name, label, expected) in cases {
        let label = label.map(|(name, value): (&str, &str)| OperationLabel { name: name.into(), value: value.into() });
        let expected = expected.map(|(name, value): (&str, &str)| VcsOperationLabel { name: name.into(), value: value.into() });
        assert_eq!(label_for_vcs(label.as_ref()), expected, "{name}");
    }
}
