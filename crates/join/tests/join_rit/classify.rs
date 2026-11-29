use super::support::Fixture;

#[test]
fn rit_b_a_real_tree_comes_back_as_a_git_error_through_first_resolve() {
    // resolve -> classify_conflicted -> real ls-tree directory entry: join passes gitio's refusal on as
    // JoinRunError::Git, after listing that one path and before any tree or ref write.
    let f = Fixture::new();
    f.state(r#"["vendor/lib"]"#, r#"["vendor/lib"]"#, false);
    let before = f.snapshot();
    let answer = f.answer_in_shim();
    assert!(answer.starts_with("Err(Git("), "expected JoinRunError::Git, got {answer}");
    assert_eq!(f.trace(), "ls-tree\n");
    f.unchanged(&before);
}
