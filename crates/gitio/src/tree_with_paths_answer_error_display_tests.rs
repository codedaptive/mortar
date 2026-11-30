use crate::{GitError, TreeWithPathsAnswerError, TreeWithPathsRefusal};
use std::path::PathBuf;

#[test]
fn shows_each_failure() {
    let cases = [
        (
            "refused",
            TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::FolderInFrom { path: PathBuf::from("dir") }),
            "not a file entry: \"dir\" is a folder",
        ),
        (
            "unreadable",
            TreeWithPathsAnswerError::Unreadable { message: "write-tree answered no tree id: \"x\"".to_string() },
            "git's answer could not be used: write-tree answered no tree id: \"x\"",
        ),
        (
            "git",
            TreeWithPathsAnswerError::Git(GitError {
                args: vec!["write-tree".to_string()],
                code: Some(128),
                stderr: "fatal: bad tree\n".to_string(),
            }),
            "git write-tree: exit code 128: fatal: bad tree",
        ),
    ];
    for (name, error, expected) in cases {
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), expected, "{name}");
    }
}
