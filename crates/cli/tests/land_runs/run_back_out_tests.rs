//! `ccwuji back-out`: after a fast-forward landing, integration goes back to main's tip, the integration worktree's
//! files follow it and the squash ref stays; a repeat, and a repository where nothing landed, have nothing to back
//! out; an extra word is a usage error (exit 2) with back-out's usage line as next and integration unmoved.
//! Drives the ccwuji binary against real git and the crates below cli; the cli lane owns it.
//! The squash and the landing are made in setup through land::squash_with_commit_hooks and land::land_batch under the land lock.
//! Tests to write (not written here):
//! - the land lock held by a live pid: exit 4 (cli with oplog's locks);
//! - without a config: exit 2, next ccwuji init (the shell's load_config);
//! - each LandError variant's text that needs git or the op log to fail;
//! - acceptance step 1's checks 7, 9, 11 and 12 through these verbs on two zones;
//! - back-out with --key: the key names the lock holder only.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::support::{Config, ZoneConfig, write_fixture_config, CHILD_ENV};
use gitio::Git;
use crate::json::check;
use land::{BatchLandAnswer, LandRefs, Squash, SquashAnswer};
use oplog::{KillPidProbe, LockName};
use testkit::{raw_git, RawGitOpts, TestRepo};

const USAGE: &str = "ccwuji back-out --actor <name> [--key <operation key>] [--json]";
const SQUASH_A: &str = "refs/wuji/squash/a";
const X: &str = "x1\nx2\nx3\n";
const X_ZONE: &str = "zone edit of x1\nx2\nx3\n";

/// A throwaway repository (removed on drop) with zones a (src/a) and b (src/b), main's first commit holding
/// src/a/x, src/b/y and Cargo.toml, integration at that commit, zone/a one commit ahead editing src/a/x, and its
/// canonical root.
fn repo() -> (TestRepo, PathBuf) {
    let repo = TestRepo::new().unwrap();
    let root = gitio::git_path(&repo.path.canonicalize().unwrap());
    write_fixture_config(&root, &Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([
            ("a".into(), ZoneConfig { paths: vec!["src/a".into()] }),
            ("b".into(), ZoneConfig { paths: vec!["src/b".into()] }),
        ]),
        root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: snapshot::DEFAULT_SIZE_CAP,
        floor_bytes: 0, formatter: None,
    }).unwrap();
    write(&root, "src/a/x", X);
    write(&root, "src/b/y", "y\n");
    write(&root, "Cargo.toml", "[workspace]\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "first"]);
    git(&root, &["branch", "integration"]);
    git(&root, &["checkout", "-q", "-b", "zone/a"]);
    write(&root, "src/a/x", X_ZONE);
    git(&root, &["commit", "-qam", "edit src/a/x"]);
    git(&root, &["checkout", "-q", "main"]);
    (repo, root)
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A setup git command in `dir`, asserted to succeed; its stdout, trimmed.
fn git(dir: &Path, args: &[&str]) -> String {
    String::from_utf8(raw_git(dir, args, &RawGitOpts::default()).stdout).unwrap().trim_end().to_string()
}

fn tip(root: &Path, refname: &str) -> String {
    git(root, &["rev-parse", "--verify", refname])
}

/// The integration worktree, made at `<tmp>/int` (tmp a second throwaway directory); its canonical path.
fn integration_worktree(root: &Path, tmp: &TestRepo) -> PathBuf {
    let folder = gitio::git_path(&tmp.path.canonicalize().unwrap()).join("int");
    git(root, &["worktree", "add", "-q", folder.to_str().unwrap(), "integration"]);
    folder
}

/// Zone a squashed through land::squash_with_commit_hooks, then landed through land::land_batch, both under the land lock after recover,
/// as the cli does; the landing is asserted to have fast-forwarded integration to the squash.
fn squash_and_land(root: &Path) -> Squash {
    let git = Git::new(root);
    let common = git.common_dir().unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    oplog::with_lock(&git, &common, &LockName::Land, "back-out-setup", &KillPidProbe, || {
        oplog::recover(&git, &common).unwrap();
        let SquashAnswer::Made(squash) = land::squash_with_commit_hooks(&git, &refs, "a", "back-out-setup", None).unwrap() else {
            panic!("setup squash was not made");
        };
        let landed = land::land_batch(&git, &refs, &squash, "back-out-setup").unwrap();
        assert_eq!(landed, BatchLandAnswer::Landed { integration: squash.commit.clone() });
        Ok::<_, std::io::Error>(squash)
    }).unwrap()
}

/// `ccwuji <args>` run in `root`, git's config isolated.
fn ccwuji(root: &Path, args: &[&str]) -> Output {
    let tmp = crate::support::OwnDir::new();
    Command::new(env!("CARGO_BIN_EXE_ccwuji")).current_dir(root).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", &tmp.0)
        .env("TMP", &tmp.0).env("TEMP", &tmp.0)
        .env("CODETEAM_SESSION", "back-out-test").stdin(Stdio::null()).args(args).output().unwrap()
}

fn back_out(root: &Path) -> Output {
    ccwuji(root, &["--actor", "accept", "--json", "back-out"])
}

#[test]
fn back_out_after_a_fast_forward_landing_puts_integration_and_its_folder_back_on_main() {
    let (_repo, root) = repo();
    let tmp = TestRepo::new().unwrap();
    let folder = integration_worktree(&root, &tmp);
    let squash = squash_and_land(&root);
    let main = tip(&root, "refs/heads/main");
    git(&folder, &["read-tree", "-m", "-u", &main, squash.commit.as_str()]);
    assert_eq!(fs::read_to_string(folder.join("src/a/x")).unwrap(), X_ZONE);
    let report = check(back_out(&root), "back-out", 0, "backed-out");
    assert_eq!(report.text("change_id"), squash.change_id.as_str());
    assert_eq!(report.text("integration"), main);
    assert_eq!(report.text("folder"), folder.to_str().unwrap());
    assert_eq!(tip(&root, "refs/heads/integration"), main);
    assert_eq!(fs::read_to_string(folder.join("src/a/x")).unwrap(), X);
    assert_eq!(git(&folder, &["status", "--porcelain"]), "");
    assert_eq!(tip(&root, SQUASH_A), squash.commit.as_str());
}

#[test]
fn back_out_repeated_has_nothing_to_back_out() {
    let (_repo, root) = repo();
    let tmp = TestRepo::new().unwrap();
    integration_worktree(&root, &tmp);
    squash_and_land(&root);
    check(back_out(&root), "back-out", 0, "backed-out");
    check(back_out(&root), "back-out", 0, "nothing-to-back-out");
    assert_eq!(tip(&root, "refs/heads/integration"), tip(&root, "refs/heads/main"));
}

#[test]
fn back_out_with_nothing_landed_and_no_worktree_has_nothing_to_back_out() {
    let (_repo, root) = repo();
    let main = tip(&root, "refs/heads/main");
    let report = check(back_out(&root), "back-out", 0, "nothing-to-back-out");
    assert!(report.is_null("folder"));
    assert_eq!(tip(&root, "refs/heads/integration"), main);
}

#[test]
fn back_out_with_an_extra_word_is_usage_and_leaves_integration() {
    let (_repo, root) = repo();
    let squash = squash_and_land(&root);
    let report = check(ccwuji(&root, &["--actor", "accept", "--json", "back-out", "now"]), "back-out", 2, "usage");
    assert_eq!(report.text("next"), USAGE);
    assert_eq!(tip(&root, "refs/heads/integration"), squash.commit.as_str());
}
