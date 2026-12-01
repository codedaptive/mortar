use crate::fixture::{files, repo};
use gitio::{TreeWithPathsAnswerError, TreeWithPathsRefusal};
use std::path::PathBuf;
// Unix only: a git shim script, and a Unix signal (kill -9).
#[cfg(unix)]
use gitio::{Git, Oid};
// Unix only: a git shim script, and a Unix signal (kill -9).
#[cfg(unix)]
use std::fs;
// Unix only: a git shim script, and a Unix signal (kill -9).
#[cfg(unix)]
use testkit::{path_with_first, test_child, write_git_path_shim};

#[test]
fn tree_with_paths_answered_returns_selected_tree_or_unusable_refusal() {
    let r = repo();
    let base = files(&r.git, &[("file", b"base"), ("keep", b"base")]);
    let from = files(&r.git, &[("file", b"from"), ("keep", b"from")]);
    let expected = files(&r.git, &[("file", b"from"), ("keep", b"base")]);
    let selected = [PathBuf::from("file")];
    assert_ne!(expected, base);
    assert_eq!(r.git.tree_with_paths_answered(&base, &from, &selected), Ok(expected));

    let answer = r.git.tree_with_paths_answered(&base, &from, &[PathBuf::from("")]);
    assert!(matches!(answer, Err(TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Unusable { .. }))), "{answer:?}");
}

// Unix only: a git shim script, and a Unix signal (kill -9).
#[cfg(unix)]
#[test]
fn tree_with_paths_answered_reports_killed_git() {
    let r = repo();
    let base = files(&r.git, &[("file", b"base")]);
    let from = files(&r.git, &[("file", b"from")]);
    let shim = r.path.join(".git/shim");
    fs::create_dir(&shim).unwrap();
    write_git_path_shim(&shim, b"if has_arg ls-tree \"$@\" || has_arg read-tree \"$@\"; then\n  : > \"${0%/*}/killed\"\n  kill -9 $$\nfi\nexec \"$real_git\" \"$@\"\n").unwrap();
    let output = test_child("tree_with_paths_answered::worker").unwrap()
        .env("PATH", path_with_first(&shim)).env("REPO", &r.path)
        .env("BASE", base.as_str()).env("FROM", from.as_str()).output().unwrap();
    assert!(shim.join("killed").is_file());
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
}

// Unix only: a git shim script, and a Unix signal (kill -9).
#[cfg(unix)]
#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    let base = Oid::parse(&std::env::var("BASE").unwrap()).unwrap();
    let from = Oid::parse(&std::env::var("FROM").unwrap()).unwrap();
    let answer = Git::new(&repo).tree_with_paths_answered(&base, &from, &[PathBuf::from("file")]);
    assert!(matches!(answer, Err(TreeWithPathsAnswerError::Git(_))), "{answer:?}");
}
