//! Real-I/O integration joins for the shared testkit; nothing here measures time.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::process::Command;
use testkit::{raw_git, strip_verbatim_prefix, test_child, RawGitOpts, TestRepo};
#[cfg(unix)]
use testkit::write_git_shim;

#[test]
fn repositories_are_initialized_independently_and_removed_on_drop_or_close() {
    // Joins TestRepo::new -> real git init and config identity -> TempDir drop / TestRepo::close.
    let first = TestRepo::new().unwrap();
    let second = TestRepo::new().unwrap();
    assert_ne!(first.path, second.path);
    assert_eq!(fs::read(first.path.join(".git/HEAD")).unwrap(), b"ref: refs/heads/main\n");
    let isolated = RawGitOpts {
        env: vec![("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()), ("GIT_CONFIG_NOSYSTEM".into(), "1".into())],
        ..Default::default()
    };
    // The path is already canonical, and git's top-level answer, read as a Path and not canonicalized, equals it.
    assert_eq!(strip_verbatim_prefix(&first.path.canonicalize().unwrap()), first.path);
    let output = raw_git(&first.path, &["rev-parse", "--show-toplevel"], &isolated);
    assert_eq!(std::path::Path::new(String::from_utf8(output.stdout).unwrap().trim_end()), first.path);
    for (key, value) in [("user.name", "Wuji Test\n"), ("user.email", "test@example.invalid\n")] {
        let config = raw_git(&first.path, &["config", "--get", key], &isolated);
        assert_eq!(String::from_utf8(config.stdout).unwrap(), value, "{key}");
    }
    let first_path = first.path.clone();
    let second_path = second.path.clone();
    drop(first);
    assert!(!first_path.exists());
    assert!(second_path.join(".git/HEAD").is_file());
    second.close().unwrap();
    assert!(!second_path.exists());
}

#[test]
fn shared_child_selector_runs_the_requested_worker_with_its_environment() {
    // Joins test_child -> this executable's ignored worker -> an independently observed marker.
    let repo = TestRepo::new().unwrap();
    let marker = repo.path.join("child-marker");
    let output = test_child("child_worker").unwrap()
        .env("WUJI_TESTKIT_CHILD_MARKER", &marker).output().unwrap();
    assert!(output.status.success(), "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read(marker).unwrap(), b"child-ran\n");
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
}

// Unix only: the shim is a #!/bin/sh script and the test reads its Unix exec bits.
#[cfg(unix)]
#[test]
fn executable_shim_delegates_arguments_to_real_git_in_the_owned_repository() {
    // Joins write_git_shim -> executable permissions -> real git repository discovery.
    let repo = TestRepo::new().unwrap();
    let shim = repo.path.join("git-shim.sh");
    write_git_shim(&shim, b"#!/bin/sh\nexec git \"$@\"\n").unwrap();
    assert_eq!(fs::metadata(&shim).unwrap().permissions().mode() & 0o777, 0o700);
    let output = Command::new(&shim).arg("-C").arg(&repo.path)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["rev-parse", "--show-toplevel"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        std::path::Path::new(String::from_utf8(output.stdout).unwrap().trim_end()).canonicalize().unwrap(),
        repo.path.canonicalize().unwrap()
    );
}

#[test]
#[ignore = "subprocess entry point; the parent verifies its independent filesystem outcome"]
fn child_worker() {
    let marker = std::env::var_os("WUJI_TESTKIT_CHILD_MARKER").unwrap();
    fs::write(marker, b"child-ran\n").unwrap();
}
