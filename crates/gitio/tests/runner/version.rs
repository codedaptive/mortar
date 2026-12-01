//! Git::version through a PATH shim in a fresh process and through the installed git.

use crate::support::{raw_opts, GitRepo};
use gitio::Version;
use testkit::raw_git;
// Unix only: a git shim script.
#[cfg(unix)]
use gitio::Git;
// Unix only: a git shim script.
#[cfg(unix)]
use std::{fs, path::PathBuf};
// Unix only: a git shim script.
#[cfg(unix)]
use testkit::{path_with_first, test_child, write_git_path_shim};

// Unix only: a git shim script.
#[cfg(unix)]
fn shim_version(repo: &GitRepo, line: &str) -> String {
    let shim = repo.path.join(".git/version-shim");
    fs::create_dir(&shim).unwrap();
    let script = format!(
        "if has_arg version \"$@\" || has_arg --version \"$@\"; then printf '%s\\n' '{line}'; exit 0; fi\nexec \"$real_git\" \"$@\"\n"
    );
    write_git_path_shim(&shim, script.as_bytes()).unwrap();
    let output = test_child("version::worker").unwrap()
        .env("PATH", path_with_first(&shim)).env("REPO", &repo.path).output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    stdout.lines().find_map(|line| line.strip_prefix("VERSION_RESULT="))
        .unwrap_or_else(|| panic!("missing version result: {stdout}")).to_string()
}

// Unix only: a git shim script.
#[cfg(unix)]
#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    match Git::new(&repo).version() {
        Ok(v) => println!("VERSION_RESULT=ok {}.{}.{}", v.major, v.minor, v.patch),
        Err(e) => println!("VERSION_RESULT=error {:?} {:?} {}", e.args, e.code, e.stderr),
    }
}

/// The release `git version` output names, read by the rule Version::parse documents: the first word after
/// "git version " on the first line, as X.Y[.Z], a missing patch read as 0 and a fourth dotted part ignored.
fn release_token(stdout: &str) -> String {
    let first = stdout.lines().next().unwrap_or("");
    let rest = first.strip_prefix("git version ").unwrap_or_else(|| panic!("not git version output: {stdout:?}"));
    let word = rest.split_whitespace().next().unwrap_or_else(|| panic!("no release in: {stdout:?}"));
    let parts: Vec<&str> = word.split('.').collect();
    assert!(parts.len() >= 2, "release needs major and minor: {stdout:?}");
    format!("{}.{}.{}", parts[0], parts[1], parts.get(2).copied().unwrap_or("0"))
}

fn installed_version_stdout(repo: &GitRepo) -> String {
    String::from_utf8(raw_git(&repo.git.repo, &["version"], &raw_opts()).stdout).unwrap()
}

// Unix only: a git shim script.
#[cfg(unix)]
#[test]
fn git_version_reports_shimmed_release() {
    let mut failures = Vec::new();
    for (line, expected) in [
        ("git version 2.45.4", "error [] None git 2.45.4 found; mortar needs git 2.46 or newer"),
        ("git version 2.46.0", "ok 2.46.0"),
        ("git version 2.46.0 (Apple Git-150)", "ok 2.46.0"),
    ] {
        let actual = shim_version(&GitRepo::new(), line);
        if actual != expected {
            failures.push(format!("{line:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn version_parse_of_the_installed_gits_output_equals_its_release_token() {
    let stdout = installed_version_stdout(&GitRepo::new());
    let v = Version::parse(stdout.as_bytes()).unwrap();
    assert_eq!(format!("{}.{}.{}", v.major, v.minor, v.patch), release_token(&stdout));
}

#[test]
fn git_version_on_the_installed_git_returns_its_release_or_the_floor_refusal() {
    let repo = GitRepo::new();
    let token = release_token(&installed_version_stdout(&repo));
    match repo.git.version() {
        Ok(v) => assert_eq!(format!("{}.{}.{}", v.major, v.minor, v.patch), token),
        Err(e) => {
            assert_eq!(e.code, None);
            assert!(e.stderr.starts_with(&format!("git {token} found; ")), "{e:?}");
        }
    }
}
