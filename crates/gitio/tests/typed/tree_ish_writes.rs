use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use gitio::{FolderMoveOutcome, Git, HookedCommitOutcome, Oid};
use std::{fs, panic::catch_unwind, path::PathBuf};
use testkit::{raw_git, RawGitOpts};

fn annotated_tag(git: &Git, name: &str, commit: &Oid) -> Oid {
    raw_git(&git.repo, &["tag", "-a", "-m", "t", name, commit.as_str()], &raw_opts());
    let output = raw_git(&git.repo, &["rev-parse", name], &raw_opts());
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
}

fn non_utf8_commit(git: &Git, tree: &Oid) -> Oid {
    let mut object = format!("tree {}\nauthor ", tree.as_str()).into_bytes();
    object.extend_from_slice(b"Author\xff <author@example.com> 1234567890 +0000\ncommitter Committer <committer@example.com> 1234567890 +0000\n\nmessage\xff\n");
    let output = raw_git(&git.repo, &["hash-object", "-t", "commit", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(object), ..raw_opts()
    });
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
}

#[test]
fn tree_ish_writes_accept_commits_and_trees() {
    let cases = [
        ("folder_move tree", "folder_move", "tree"),
        ("folder_move commit", "folder_move", "commit"),
        ("folder_move annotated tag new", "folder_move", "tag_new"),
        ("folder_move non-UTF-8 commit new", "folder_move", "non_utf8_new"),
        ("folder_move annotated tag old", "folder_move", "tag_old"),
        ("folder_move non-UTF-8 commit old", "folder_move", "non_utf8_old"),
        ("set_index tree", "set_index", "tree"),
        ("set_index commit", "set_index", "commit"),
        ("set_index annotated tag", "set_index", "tag_new"),
        ("set_index non-UTF-8 commit", "set_index", "non_utf8_new"),
        ("write_blob_paths tree", "write_blob_paths", "tree"),
        ("write_blob_paths commit", "write_blob_paths", "commit"),
        ("write_blob_paths annotated tag", "write_blob_paths", "tag_new"),
        ("write_blob_paths non-UTF-8 commit", "write_blob_paths", "non_utf8_new"),
        ("tree_with_paths_answered commits", "tree_with_paths_answered", "commit"),
    ];
    let mut failed = Vec::new();
    for (name, operation, input) in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let old_tree = tree(&r.git, &[("file", b"old\n"), ("keep", b"base\n")]);
            let new_tree = tree(&r.git, &[("file", b"new\n"), ("keep", b"other\n")]);
            let old_commit = commit(&r.git, &old_tree, &[], "old\n");
            let new_commit = commit(&r.git, &new_tree, std::slice::from_ref(&old_commit), "new\n");
            set_ref(&r.git, "refs/heads/main", &old_commit);
            raw_git(&r.git.repo, &["checkout", "--force", "main"], &raw_opts());
            let (old, new) = match input {
                "tree" => (old_tree.clone(), new_tree.clone()),
                "commit" => (old_commit.clone(), new_commit.clone()),
                "tag_new" => (old_tree.clone(), annotated_tag(&r.git, "new-tag", &new_commit)),
                "non_utf8_new" => (old_tree.clone(), non_utf8_commit(&r.git, &new_tree)),
                "tag_old" => (annotated_tag(&r.git, "old-tag", &old_commit), new_tree.clone()),
                "non_utf8_old" => (non_utf8_commit(&r.git, &old_tree), new_tree.clone()),
                _ => unreachable!(),
            };
            match operation {
                "folder_move" => {
                    let answer = r.git.folder_move(&r.path, &old, &new);
                    assert!(matches!(answer, Ok(FolderMoveOutcome::Moved)), "{name}: {answer:?}");
                    assert_eq!(fs::read(r.path.join("file")).unwrap(), b"new\n", "{name}");
                    let head = raw_git(&r.git.repo, &["rev-parse", "HEAD"], &raw_opts());
                    assert_eq!(std::str::from_utf8(&head.stdout).unwrap().trim(), old_commit.as_str(), "{name}");
                }
                "set_index" => {
                    let answer = r.git.set_index(&r.path, &new);
                    assert!(answer.is_ok(), "{name}: {answer:?}");
                    let index = raw_git(&r.git.repo, &["write-tree"], &raw_opts());
                    assert_eq!(std::str::from_utf8(&index.stdout).unwrap().trim(), new_tree.as_str(), "{name}");
                }
                "write_blob_paths" => {
                    let answer = r.git.write_blob_paths(&r.path, &new, &[PathBuf::from("file")]);
                    assert!(answer.is_ok(), "{name}: {answer:?}");
                    assert_eq!(fs::read(r.path.join("file")).unwrap(), b"new\n", "{name}");
                }
                "tree_with_paths_answered" => {
                    let paths = [PathBuf::from("file")];
                    let expected = tree(&r.git, &[("file", b"new\n"), ("keep", b"base\n")]);
                    let from_trees = r.git.tree_with_paths_answered(&old_tree, &new_tree, &paths);
                    assert!(matches!(&from_trees, Ok(id) if id == &expected), "{name}: tree inputs: {from_trees:?}");
                    let answer = r.git.tree_with_paths_answered(&old, &new, &paths);
                    assert!(matches!(&answer, Ok(id) if id == &expected), "{name}: {answer:?}");
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
fn tree_ish_writes_commit_with_hooks() {
    let mut failed = Vec::new();
    for name in ["commit", "annotated tag", "tree"] {
        let result = catch_unwind(|| {
            let r = repo();
            let contents = tree(&r.git, &[("file", b"contents\n")]);
            let original = commit(&r.git, &contents, &[], "original\n");
            let input = match name {
                "commit" => original.clone(),
                "annotated tag" => annotated_tag(&r.git, "tag", &original),
                "tree" => contents.clone(),
                _ => unreachable!(),
            };
            let answer = r.git.commit_with_hooks(&input, &[], "hooked\n", None, None);
            assert!(matches!(&answer, Ok(HookedCommitOutcome::Committed { .. })), "{name}: {answer:?}");
            if let Ok(HookedCommitOutcome::Committed { commit, .. }) = answer {
                let output = raw_git(&r.git.repo, &["rev-parse", &format!("{}^{{tree}}", commit.as_str())], &raw_opts());
                assert_eq!(std::str::from_utf8(&output.stdout).unwrap().trim(), contents.as_str(), "{name}");
            }
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
