//! CLI run_guard_install -> Land check_hooks_path/guard_install -> Gitio, then Git's installed
//! reference-transaction hook -> CLI run_guard_hook -> Land guard_decide from a different linked worktree.
//! The actual Cargo binary folder is first on install's PATH, and a folder whose `ccwuji` is this build is first on
//! git's; the fixture owns every repository, worktree and hook.

use crate::json::check;
use crate::hook_bin::hook_bin;
use crate::support::{raw, Fixture, OwnDir, CHILD_ENV};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use testkit::path_with_first;

fn git(fixture: &Fixture, cwd: &Path, args: &[&str]) -> Output {
    let tmp = OwnDir::new();
    let bin = hook_bin(&tmp.0);
    Command::new("git")
        .arg("-C").arg(cwd).args(args)
        // In particular, no inherited WUJI_OP may authorize the attempted protected move.
        .env_clear().envs(CHILD_ENV)
        .env("LC_ALL", "C").env("PATH", path_with_first(&bin))
        .env("HOME", &fixture.root).env("USERPROFILE", &fixture.root).env("TMPDIR", &fixture.tmp.0)
        .env("TMP", &fixture.tmp.0).env("TEMP", &fixture.tmp.0)
        .stdin(Stdio::null()).output().unwrap()
}

fn git_ok(fixture: &Fixture, cwd: &Path, args: &[&str]) -> String {
    let output = git(fixture, cwd, args);
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim_end_matches('\n').to_string()
}

#[test]
fn absolute_hooks_installed_from_one_linked_worktree_guard_a_second_linked_worktree() {
    let fixture = Fixture::new();
    let old = fixture.base.as_str();
    let new = fixture.commit(&fixture.base, &[("src/file", b"second commit\n")], "second\n");
    assert_ne!(new, fixture.base);
    raw(&fixture.git, &["update-ref", "refs/heads/integration", old]);
    raw(&fixture.git, &["update-ref", "refs/heads/probe", old]);
    let hooks = fixture.root.join("shared hooks");
    assert!(hooks.is_absolute());
    raw(&fixture.git, &["config", "core.hooksPath", hooks.to_str().unwrap()]);

    let binary = Path::new(env!("CARGO_BIN_EXE_ccwuji")).canonicalize().unwrap();
    let installed = fixture.command(&fixture.zone, &["--actor", "harness", "--json", "guard", "install"])
        .env("PATH", path_with_first(binary.parent().unwrap())).output().unwrap();
    let report = check(installed, "guard", 0, "installed");
    assert_eq!(report.text("hooks_dir"), hooks.to_str().unwrap());
    assert_eq!(std::fs::read_to_string(hooks.join("reference-transaction")).unwrap(),
        "#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n");
    assert!(!fixture.common.join("hooks/reference-transaction").exists());

    // A worktree made after installation must be covered without installing a second copy of the hooks.
    let second = fixture.root.join("second linked worktree");
    git_ok(&fixture, &fixture.git.repo, &["worktree", "add", "-b", "second", second.to_str().unwrap()]);
    assert!(fixture.zone.join(".git").is_file());
    assert!(second.join(".git").is_file());
    assert_ne!(fixture.zone, second);
    // Compared as paths: git on Windows prints C:/ where the fixture's path has C:\.
    assert_eq!(Path::new(&git_ok(&fixture, &second, &["rev-parse", "--path-format=absolute", "--git-common-dir"])),
        fixture.common);
    assert_eq!(git_ok(&fixture, &second, &["config", "--type=path", "--get", "core.hooksPath"]),
        hooks.to_str().unwrap());
    assert_eq!(git_ok(&fixture, &second, &["rev-parse", "refs/heads/integration"]), old);

    // A real unprotected move succeeds through the same hook, excluding a missing/broken executable as the oracle.
    git_ok(&fixture, &second, &["update-ref", "refs/heads/probe", new.as_str(), old]);
    assert_eq!(git_ok(&fixture, &second, &["rev-parse", "refs/heads/probe"]), new.as_str());
    let refused = git(&fixture, &second, &["update-ref", "refs/heads/integration", new.as_str(), old]);
    assert!(!refused.status.success(), "unguarded second-worktree move: {refused:?}");
    // The guard's three lines; git's own line after them differs between git versions, so it is not pinned.
    let stderr = String::from_utf8(refused.stderr).unwrap();
    assert!(stderr.starts_with(concat!(
        "only Wuji moves refs/heads/integration\n",
        "owner: the landing surface: ccwuji land and ccwuji publish\n",
        "next: bring your work in with `ccwuji join`, or ask for a landing\n",
    )), "{stderr}");
    assert_eq!(git_ok(&fixture, &second, &["rev-parse", "refs/heads/integration"]), old);
    assert_eq!(git_ok(&fixture, &fixture.zone, &["rev-parse", "refs/heads/integration"]), old);
}
