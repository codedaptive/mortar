use super::support::Fixture;
use join::JoinRunError;

#[test]
fn rit_b_a_real_tree_comes_back_as_a_git_error_through_first_resolve() {
    // resolve -> classify_conflicted -> real ls-tree directory entry: join passes gitio's refusal on as
    // JoinRunError::Git and changes nothing; the shim trace shows it listed that one path and wrote no tree or ref.
    let f = Fixture::new();
    f.state(r#"["vendor/lib"]"#, r#"["vendor/lib"]"#, false);
    let before = f.snapshot();
    let answer = f.resolve_here();
    assert!(matches!(answer, Err(JoinRunError::Git(_))), "expected JoinRunError::Git, got {answer:?}");
    f.unchanged(&before);
    // Windows lacks an exec-bit #!/bin/sh git on PATH: the shim trace shows resolve listed only that one path.
    #[cfg(unix)]
    {
        let answer = f.answer_in_shim();
        assert!(answer.starts_with("Err(Git("), "expected JoinRunError::Git, got {answer}");
        assert_eq!(f.trace(), "ls-tree\n");
        f.unchanged(&before);
    }
}
