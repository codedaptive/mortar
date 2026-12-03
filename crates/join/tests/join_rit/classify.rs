use super::support::Fixture;
use gitio::GitError;
use join::{JoinAnswer, JoinRunError};

#[test]
fn rit_b_a_real_tree_comes_back_as_a_git_error_through_first_resolve() {
    // resolve -> classify_conflicted -> real ls-tree directory entry: join passes gitio's not-a-blob refusal for that
    // path on as JoinRunError::Git and changes nothing; the shim trace shows it listed that one path and wrote no tree
    // or ref.
    let f = Fixture::new();
    f.state(r#"["vendor/lib"]"#, r#"["vendor/lib"]"#, false);
    let before = f.snapshot();
    // gitio's refusal for a folder at the path: no args, no exit code, its text naming the path and git's type.
    let expected = format!("{:?}", Err::<JoinAnswer, _>(JoinRunError::Git(GitError {
        args: Vec::new(), code: None, stderr: r#"not a blob: "vendor/lib" is a "tree""#.into(),
    })));
    assert_eq!(format!("{:?}", f.resolve_here()), expected);
    f.unchanged(&before);
    // Windows lacks an exec-bit #!/bin/sh git on PATH: the shim trace shows resolve listed only that one path.
    #[cfg(unix)]
    {
        assert_eq!(f.answer_in_shim(), expected);
        assert_eq!(f.trace(), "ls-tree\n");
        f.unchanged(&before);
    }
}
