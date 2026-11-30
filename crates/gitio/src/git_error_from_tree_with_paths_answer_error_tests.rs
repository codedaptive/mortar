use crate::{GitError, TreeWithPathsAnswerError, TreeWithPathsRefusal};
use std::path::PathBuf;

#[test]
fn converts_tree_with_paths_answer_errors() {
    let cases = [
        (
            "refused",
            TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Unusable { path: PathBuf::from("") }),
            GitError { args: vec![], code: None, stderr: "not a usable path (empty): \"\"".to_string() },
        ),
        (
            "unreadable",
            TreeWithPathsAnswerError::Unreadable { message: "write-tree answered no tree id".into() },
            GitError { args: vec![], code: None, stderr: "write-tree answered no tree id".to_string() },
        ),
        (
            "git",
            TreeWithPathsAnswerError::Git(GitError {
                args: vec!["ls-tree".into()],
                code: Some(128),
                stderr: "fatal: not a tree object\n".into(),
            }),
            GitError {
                args: vec!["ls-tree".to_string()],
                code: Some(128),
                stderr: "fatal: not a tree object\n".to_string(),
            },
        ),
    ];
    for (name, input, expected) in cases {
        assert_eq!(GitError::from(input), expected, "{name}");
    }
}
