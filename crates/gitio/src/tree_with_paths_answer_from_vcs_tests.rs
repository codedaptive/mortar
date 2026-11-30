use crate::tree_with_paths_answer_from_vcs::tree_with_paths_answer_from_vcs;
use crate::{GitError, Oid, TreeWithPathsAnswerError, TreeWithPathsRefusal};
use ccvcslib::{Revision, TreeWithPathsOutcome, VcsError, VcsFailure};
use std::path::PathBuf;

const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

#[test]
fn converts_tree_with_paths_answers() {
    use ccvcslib::TreeWithPathsRefusal as Vcs;
    use TreeWithPathsAnswerError::{Git, Refused, Unreadable};
    let failed = |message: &str, exit_status| Err(VcsError::Failed(VcsFailure { message: message.into(), exit_status }));
    let refused = |refusal| Ok(TreeWithPathsOutcome::Refused(refusal));
    let unreadable = |message: &str| Err(Unreadable { message: message.into() });
    let git = |code, stderr: &str| Err(Git(GitError { args: Vec::new(), code, stderr: stderr.into() }));
    let path = PathBuf::from;
    let cases = [
        ("tree", Ok(TreeWithPathsOutcome::Tree(Revision(TREE.into()))), Ok(Oid::parse(TREE).unwrap())),
        (
            "tree id that is no id",
            Ok(TreeWithPathsOutcome::Tree(Revision("xyz".into()))),
            unreadable("not a git object id (40 or 64 lowercase hex chars): \"xyz\""),
        ),
        (
            "unusable",
            refused(Vcs::Unusable { path: String::new() }),
            Err(Refused(TreeWithPathsRefusal::Unusable { path: path("") })),
        ),
        (
            "not as stored",
            refused(Vcs::NotAsStored { path: "a/../b".into() }),
            Err(Refused(TreeWithPathsRefusal::NotAsStored { path: path("a/../b") })),
        ),
        (
            "overlap",
            refused(Vcs::Overlap { folder: "f".into(), inner: "f/x".into() }),
            Err(Refused(TreeWithPathsRefusal::Overlap { folder: path("f"), inner: path("f/x") })),
        ),
        (
            "folder in from",
            refused(Vcs::FolderInFrom { path: "dir".into() }),
            Err(Refused(TreeWithPathsRefusal::FolderInFrom { path: path("dir") })),
        ),
        (
            "folder in base",
            refused(Vcs::FolderInBase { path: "old".into() }),
            Err(Refused(TreeWithPathsRefusal::FolderInBase { path: path("old") })),
        ),
        (
            "write-tree answered no tree id",
            failed("write-tree answered no tree id: \"oops\"", None),
            unreadable("write-tree answered no tree id: \"oops\""),
        ),
        ("ls-tree record", failed("ls-tree record \"bad\"", None), unreadable("ls-tree record \"bad\"")),
        ("empty answer", failed("empty answer", None), unreadable("empty answer")),
        (
            "temporary index",
            failed("temporary index path is not UTF-8: /tmp/x", None),
            unreadable("temporary index path is not UTF-8: /tmp/x"),
        ),
        ("not a revision id", failed("not a revision id", None), unreadable("not a revision id")),
        ("git exit", failed("fatal: bad tree", Some(128)), git(Some(128), "fatal: bad tree")),
        (
            "unreadable words with an exit code",
            failed("empty answer", Some(1)),
            git(Some(1), "empty answer"),
        ),
        ("killed git", failed("", None), git(None, "")),
        ("killed git with stderr", failed("error: partial", None), git(None, "error: partial")),
        (
            "cannot make a temporary folder",
            failed("cannot make a temporary folder: denied", None),
            git(None, "cannot make a temporary folder: denied"),
        ),
        ("not a working copy", Err(VcsError::NotAWorkingCopy), git(Some(128), "fatal: not a git repository")),
        ("unavailable", Err(VcsError::Unavailable), git(None, "git could not be run")),
    ];
    for (name, answer, expected) in cases {
        assert_eq!(tree_with_paths_answer_from_vcs(answer), expected, "{name}");
    }
}
