use crate::fixture::{commit, repo, set_ref, tree};
use gitio::{Git, RunOpts};
use std::fs;

#[test]
fn put_on_branch_preserves_worktree_index_and_commit_or_refuses_missing_branch() {
    for (branch, exists) in [("refs/heads/feature", true), ("refs/heads/missing", false)] {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("file", b"base\n")]), &[], "base\n");
        set_ref(&r.git, "refs/heads/feature", &base);
        let folder = r.path.join("linked");
        r.git.run(&["worktree", "add", "--detach", folder.to_str().unwrap(), base.as_str()], &RunOpts::default()).unwrap();
        let linked = Git { repo: folder.clone(), ..r.git.clone() };
        fs::write(folder.join("file"), b"staged\n").unwrap();
        linked.run(&["add", "file"], &RunOpts::default()).unwrap();
        fs::write(folder.join("file"), b"working\n").unwrap();

        let result = r.git.put_on_branch(&folder, branch, None);
        assert_eq!(result.is_ok(), exists, "{branch}");
        let symbolic = linked.run(&["symbolic-ref", "-q", "HEAD"], &RunOpts { answer_codes: vec![1], ..RunOpts::default() }).unwrap();
        let listed = r.git.run(&["worktree", "list", "--porcelain"], &RunOpts { read_only: true, ..RunOpts::default() }).unwrap();
        let listing = String::from_utf8(listed.stdout).unwrap();
        let entry = listing.split("\n\n")
            .find(|entry| entry.lines().next().and_then(|line| line.strip_prefix("worktree "))
                .is_some_and(|path| fs::canonicalize(path).unwrap() == fs::canonicalize(&folder).unwrap()))
            .unwrap_or_else(|| panic!("{branch}: folder not listed in {listing}"));
        assert_eq!(entry.lines().any(|line| line == "branch refs/heads/feature"), exists, "{branch}: {entry}");
        if exists {
            assert_eq!(symbolic.status, 0, "{branch}");
            assert_eq!(symbolic.stdout, b"refs/heads/feature\n", "{branch}");
        } else {
            assert_eq!(symbolic.status, 1, "{branch}");
        }
        let head = linked.run(&["rev-parse", "HEAD"], &RunOpts::default()).unwrap();
        assert_eq!(String::from_utf8(head.stdout).unwrap().trim_end(), base.as_str(), "{branch}");
        assert_eq!(linked.run(&["show", ":file"], &RunOpts::default()).unwrap().stdout, b"staged\n", "{branch}");
        assert_eq!(fs::read(folder.join("file")).unwrap(), b"working\n", "{branch}");
    }
}
