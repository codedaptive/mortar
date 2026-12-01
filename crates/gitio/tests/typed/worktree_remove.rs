use crate::fixture::{commit, repo, tree};
use gitio::Git;
use std::{fs, path::{Path, PathBuf}};
use testkit::test_child;

#[test]
fn conversion_worktree_remove_relative() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("file", b"content\n")]), &[], "base\n");
    let target = r.path.join("relative-worktree");
    r.git.worktree_add(&target, &base, None).unwrap();
    let target = gitio::git_path(&target.canonicalize().unwrap());
    let other = repo();
    let cwd = other.path.join("empty-cwd");
    fs::create_dir(&cwd).unwrap();
    let output = test_child("worktree_remove::worker").unwrap()
        .current_dir(&cwd).env("REPO", &r.path).env("TARGET", &target).output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
    assert!(fs::read_dir(&cwd).unwrap().next().is_none());
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    let target = PathBuf::from(std::env::var_os("TARGET").unwrap());
    let git = Git::new(&repo);
    let result = git.worktree_remove(Path::new("relative-worktree"), true);
    assert!(result.is_ok(), "{result:?}");
    assert!(!repo.join("relative-worktree").exists());
    assert!(git.worktree_list().unwrap().iter().all(|entry| entry.path != target));
}
