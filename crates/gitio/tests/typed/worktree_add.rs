use crate::fixture::{commit, repo, tree};
use gitio::{Git, Oid};
use std::{fs, path::PathBuf};
use testkit::{raw_git, test_child, RawGitOpts};

#[test]
fn conversion_worktree_add() {
    let mut failures = Vec::new();
    for case in ["missing_parents", "missing_parents_branch", "relative", "empty", "nonempty"] {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("file", b"content\n")]), &[], "base\n");
        let other = repo();
        let cwd = other.path.join("empty-cwd");
        fs::create_dir(&cwd).unwrap();
        let output = test_child("worktree_add::worker").unwrap()
            .current_dir(&cwd).env("CASE", case).env("REPO", &r.path).env("BASE", base.as_str())
            .output().unwrap();
        let cwd_empty = fs::read_dir(&cwd).unwrap().next().is_none();
        if !output.status.success() || !cwd_empty {
            failures.push(format!("{case}: cwd_empty={cwd_empty}\n{}{}",
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let case = std::env::var("CASE").unwrap();
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    let base = Oid::parse(&std::env::var("BASE").unwrap()).unwrap();
    let target = match case.as_str() {
        "missing_parents" | "missing_parents_branch" => repo.join("missing/parent/worktree"),
        "relative" => PathBuf::from("relative-worktree"),
        _ => repo.join("existing"),
    };
    if case == "empty" || case == "nonempty" {
        fs::create_dir(&target).unwrap();
    }
    if case == "nonempty" {
        fs::write(target.join("keep"), b"untouched").unwrap();
    }
    let branch = (case == "missing_parents_branch").then_some("topic");
    let result = Git::new(&repo).worktree_add(&target, &base, branch);
    if case == "nonempty" {
        assert!(result.is_err());
        assert_eq!(fs::read(target.join("keep")).unwrap(), b"untouched");
        return;
    }
    assert!(result.is_ok(), "{result:?}");
    let actual = if case == "relative" { repo.join(target) } else { target };
    assert!(actual.join(".git").is_file());
    let head = raw_git(&actual, &["rev-parse", "HEAD"], &RawGitOpts::default());
    assert_eq!(String::from_utf8(head.stdout).unwrap().trim(), base.as_str());
    if branch.is_some() {
        let topic = raw_git(&repo, &["rev-parse", "refs/heads/topic"], &RawGitOpts::default());
        assert_eq!(String::from_utf8(topic.stdout).unwrap().trim(), base.as_str());
    }
}
