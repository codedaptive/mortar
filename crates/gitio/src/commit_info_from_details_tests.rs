use ccvcslib::{CommitDetails, Person as VcsPerson, Revision};

use crate::commit_info_from_details::commit_info_from_details;
use crate::{CommitInfo, Oid, Person};

#[test]
fn converts_commit_details() {
    let tree = "1111111111111111111111111111111111111111";
    let first = "2222222222222222222222222222222222222222";
    let second = "3333333333333333333333333333333333333333";
    let cases = [
        ("root", tree, vec![], ("Author Name", "author@example.test", "1700000000 +0100"), "subject\n\nbody\n", Some((vec![], ("Author Name", "author@example.test", "1700000000 +0100"), "subject\n\nbody\n"))),
        ("one parent", tree, vec![first], ("Author Name", "author@example.test", "1700000000 +0100"), "one\n", Some((vec!["2222222222222222222222222222222222222222"], ("Author Name", "author@example.test", "1700000000 +0100"), "one\n"))),
        ("two parents and empty date", tree, vec![first, second], ("Author Name", "author@example.test", ""), "merge\n", Some((vec!["2222222222222222222222222222222222222222", "3333333333333333333333333333333333333333"], ("Author Name", "author@example.test", ""), "merge\n"))),
        ("author line with no < and a non-ASCII message",tree, vec![], ("", "", ""), "caf\u{e9}\n", Some((vec![], ("", "", ""), "caf\u{e9}\n"))),
        ("bad tree", "not an id", vec![], ("Author Name", "author@example.test", "date"), "message", None),
        ("bad parent", tree, vec![first, "not an id"], ("Author Name", "author@example.test", "date"), "message", None),
    ];
    for (name, tree, parents, (author_name, email, date), message, expected) in cases {
        let details = CommitDetails {
            tree: Revision(tree.into()),
            parents: parents.iter().map(|id| Revision((*id).into())).collect(),
            author: VcsPerson { name: author_name.into(), email: email.into(), date: date.into() },
            committer: VcsPerson { name: "Different Committer".into(), email: "committer@example.test".into(), date: "other date".into() },
            message: message.into(),
        };
        let actual = commit_info_from_details(details);
        if let Some((expected_parents, (expected_name, expected_email, expected_date), expected_message)) = expected {
            let expected = CommitInfo {
                tree: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
                parents: expected_parents.into_iter().map(|id| Oid::parse(id).unwrap()).collect(),
                author: Person { name: expected_name.into(), email: expected_email.into(), date: Some(expected_date.into()) },
                message: expected_message.into(),
            };
            assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), expected, "{name}");
        } else {
            assert_eq!(actual.expect_err(name).code, None, "{name}");
        }
    }
}
