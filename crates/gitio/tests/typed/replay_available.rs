use crate::fixture::repo;
use gitio::Git;
use std::path::PathBuf;
use testkit::test_child;
// Unix only: a git shim script.
#[cfg(unix)]
use std::fs;
// Unix only: a git shim script.
#[cfg(unix)]
use testkit::{path_with_first, write_git_path_shim};

// Unix only: a git shim script.
#[cfg(unix)]
#[test]
fn conversion_replay_available_when_git_refuses_help() {
    let r = repo();
    let shim = r.path.join(".git/shim");
    fs::create_dir(&shim).unwrap();
    write_git_path_shim(&shim, b"if has_arg replay \"$@\" && has_arg -h \"$@\"; then exit 129; fi\nexec \"$real_git\" \"$@\"\n").unwrap();
    let output = test_child("replay_available::worker").unwrap()
        .env("PATH", path_with_first(&shim)).env("REPO", &r.path).env("EXPECTED", "false").output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
}

#[test]
fn conversion_replay_available_with_installed_git() {
    let r = repo();
    let output = test_child("replay_available::worker").unwrap()
        .env("REPO", &r.path).env("EXPECTED", "true").output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    let answer = Git::new(&repo).replay_available();
    assert_eq!(answer, Ok(std::env::var("EXPECTED").unwrap().parse::<bool>().unwrap()));
}
