use ccvcslib::{Revision, TreeWithPathsOutcome, TreeWithPathsRefusal, VcsError, VcsFailure};

use crate::peeled_tree::peeled_tree;

/// A row's expected answer: the tree id, or the error's code and stderr.
type Want = Result<&'static str, (Option<i32>, &'static str)>;

#[test]
fn peels_each_answer() {
    let tree = "1111111111111111111111111111111111111111";
    let bad = "fatal: failed to unpack tree object 2222222222222222222222222222222222222222\n";
    let failed = VcsError::Failed(VcsFailure { message: bad.into(), exit_status: Some(128) });
    let refused = TreeWithPathsOutcome::Refused(TreeWithPathsRefusal::Unusable { path: String::new() });
    let rows: [(&str, Result<TreeWithPathsOutcome, VcsError>, Want); 4] = [
        ("tree", Ok(TreeWithPathsOutcome::Tree(Revision(tree.into()))), Ok(tree)),
        ("read-tree failure", Err(failed), Err((Some(128), bad))),
        ("not a working copy", Err(VcsError::NotAWorkingCopy), Err((Some(128), "fatal: not a git repository"))),
        ("refused", Ok(refused), Err((None, "tree_with_paths refused with no paths: Unusable { path: \"\" }"))),
    ];
    for (name, answer, want) in rows {
        let got = peeled_tree(answer).map(|rev| rev.0).map_err(|e| (e.code, e.stderr));
        assert_eq!(got, want.map(str::to_string).map_err(|(code, err)| (code, err.to_string())), "{name}");
    }
}
