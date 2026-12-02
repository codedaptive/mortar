//! Land -> Gitio RITs joining guard_install, guard_status and read_guard_config on disposable TestRepos.
//! guard_installation.rs holds thirteen real-repository guard cases with literal byte/state oracles; the symlink case
//! and the hook mode asserts run on unix only.
//! check_hooks_path.rs covers the relative-path check's refusal in isolation, not its ordering with guard_install.
//! CLI run_guard_install owns that ordering.
//! Setup git commands run through testkit::raw_git; TestRepo removes its repository on drop.

use std::fs;
// Windows lacks an exec bit and a symlink.
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

use gitio::Git;
use land::{guard_install, guard_status, read_guard_config, GuardError, GuardState, HookState, LandRefs};
use testkit::{raw_git, RawGitOpts, TestRepo};

const CONFIG: &str = "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n";
const REFERENCE_TRANSACTION: &str = "#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n";
const PRE_PUSH: &str = "#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n";
const FOREIGN: &str = "#!/bin/sh\nexit 0\n";

fn git(dir: &Path) -> Git {
    Git::new(dir)
}

fn refs() -> LandRefs {
    LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    }
}

/// A fresh repository and its canonical path in git's form, without Windows' verbatim prefix.
fn repo() -> (TestRepo, PathBuf) {
    let repo = TestRepo::new().unwrap();
    let root = gitio::git_path(&repo.path.canonicalize().unwrap());
    (repo, root)
}

// Windows lacks an exec bit.
#[cfg(unix)]
fn hook_mode(path: &Path) -> u32 {
    // Include setuid, setgid and sticky bits as well as rwx bits; file type is not part of the installed permissions.
    fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

fn installed(hooks_dir: PathBuf) -> GuardState {
    GuardState { refs: Some(refs()), hooks_dir, reference_transaction: HookState::Wuji, pre_push: HookState::Wuji }
}

#[test]
fn fresh_install_writes_config_and_hooks() {
    let (_repo, root) = repo();
    guard_install(&git(&root), &refs()).unwrap();
    assert_eq!(fs::read_to_string(root.join(".git").join("wuji").join("guard.json")).unwrap(), CONFIG);
    let hooks = root.join(".git").join("hooks");
    assert_eq!(fs::read_to_string(hooks.join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(fs::read_to_string(hooks.join("pre-push")).unwrap(), PRE_PUSH);
    // Windows lacks an exec bit.
    #[cfg(unix)]
    {
        assert_eq!(hook_mode(&hooks.join("reference-transaction")), 0o755);
        assert_eq!(hook_mode(&hooks.join("pre-push")), 0o755);
    }
    assert_eq!(guard_status(&git(&root)).unwrap(), installed(hooks));
}

#[test]
fn repeat_install_changes_nothing() {
    let (_repo, root) = repo();
    guard_install(&git(&root), &refs()).unwrap();
    guard_install(&git(&root), &refs()).unwrap();
    assert_eq!(fs::read_to_string(root.join(".git").join("wuji").join("guard.json")).unwrap(), CONFIG);
    assert_eq!(fs::read_to_string(root.join(".git").join("hooks").join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(fs::read_to_string(root.join(".git").join("hooks").join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(guard_status(&git(&root)).unwrap(), installed(root.join(".git").join("hooks")));
}

#[test]
fn a_foreign_pre_push_is_refused_and_nothing_written() {
    let (_repo, root) = repo();
    let foreign = root.join(".git").join("hooks").join("pre-push");
    fs::write(&foreign, FOREIGN).unwrap();
    let result = guard_install(&git(&root), &refs());
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == foreign), "{result:?}");
    assert_eq!(fs::read_to_string(&foreign).unwrap(), FOREIGN);
    assert!(!root.join(".git").join("hooks").join("reference-transaction").exists());
    assert!(!root.join(".git").join("wuji").join("guard.json").exists());
}

#[test]
fn a_foreign_reference_transaction_is_refused_and_nothing_written() {
    let (_repo, root) = repo();
    let foreign = root.join(".git").join("hooks").join("reference-transaction");
    fs::write(&foreign, FOREIGN).unwrap();
    let result = guard_install(&git(&root), &refs());
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == foreign), "{result:?}");
    assert_eq!(fs::read_to_string(&foreign).unwrap(), FOREIGN);
    assert!(!root.join(".git").join("hooks").join("pre-push").exists());
    assert!(!root.join(".git").join("wuji").join("guard.json").exists());
}

#[test]
fn install_from_a_linked_worktree_covers_the_main_repo() {
    let (_repo, root) = repo();
    raw_git(&root, &["commit", "--allow-empty", "-m", "first"], &RawGitOpts::default());
    let linked = root.join("linked");
    raw_git(&root, &["worktree", "add", "-b", "side", linked.to_str().unwrap()], &RawGitOpts::default());
    guard_install(&git(&linked), &refs()).unwrap();
    assert_eq!(fs::read_to_string(root.join(".git").join("hooks").join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(guard_status(&git(&root)).unwrap(), installed(root.join(".git").join("hooks")));
}

#[test]
fn status_of_an_untouched_repo_and_of_a_foreign_hook() {
    let (_repo, root) = repo();
    let hooks_dir = root.join(".git").join("hooks");
    let untouched = GuardState {
        refs: None,
        hooks_dir: hooks_dir.clone(),
        reference_transaction: HookState::Missing,
        pre_push: HookState::Missing,
    };
    assert_eq!(guard_status(&git(&root)).unwrap(), untouched);
    fs::write(hooks_dir.join("pre-push"), FOREIGN).unwrap();
    let foreign = GuardState { pre_push: HookState::Foreign, ..untouched };
    assert_eq!(guard_status(&git(&root)).unwrap(), foreign);
}

#[test]
fn read_guard_config_missing_or_bad() {
    let (_repo, root) = repo();
    assert!(matches!(read_guard_config(&git(&root)), Ok(None)));
    let config = root.join(".git").join("wuji").join("guard.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "{\"remote\":\"origin\"}").unwrap();
    let result = read_guard_config(&git(&root));
    assert!(matches!(&result, Err(GuardError::BadConfig { path, .. }) if *path == config), "{result:?}");
}

/// A pre-push file holding `content` reads as Foreign, and install refuses it and writes nothing.
fn foreign_pre_push_is_reported_and_refused(content: &[u8]) {
    let (_repo, root) = repo();
    let hooks_dir = root.join(".git").join("hooks");
    let pre_push = hooks_dir.join("pre-push");
    fs::write(&pre_push, content).unwrap();
    let expected = GuardState {
        refs: None,
        hooks_dir,
        reference_transaction: HookState::Missing,
        pre_push: HookState::Foreign,
    };
    assert_eq!(guard_status(&git(&root)).unwrap(), expected);
    let result = guard_install(&git(&root), &refs());
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == pre_push), "{result:?}");
    assert_eq!(fs::read(&pre_push).unwrap(), content);
    assert!(!root.join(".git").join("hooks").join("reference-transaction").exists());
    assert!(!root.join(".git").join("wuji").join("guard.json").exists());
}

#[test]
fn foreign_pre_push_holding_the_reference_transaction_script() {
    foreign_pre_push_is_reported_and_refused(REFERENCE_TRANSACTION.as_bytes());
}

#[test]
fn foreign_pre_push_of_the_exact_script_plus_one_byte() {
    foreign_pre_push_is_reported_and_refused(format!("{PRE_PUSH}\n").as_bytes());
}

#[test]
fn foreign_pre_push_that_is_empty() {
    foreign_pre_push_is_reported_and_refused(b"");
}

// Windows lacks a symlink and an exec bit.
#[cfg(unix)]
#[test]
fn guard_install_preserves_victims_and_links_at_old_fixed_temp_names() {
    // Joins Land guard_install/write_replacing -> Gitio common_dir/hooks_path -> real file replacement.
    let (_repo, root) = repo();
    let hooks = root.join(".git").join("hooks");
    let wuji = root.join(".git").join("wuji");
    fs::create_dir_all(&hooks).unwrap();
    fs::create_dir_all(&wuji).unwrap();
    let planted = [
        (hooks.join("pre-push.mortar-tmp"), root.join("victim-pre-push")),
        (hooks.join("reference-transaction.mortar-tmp"), root.join("victim-reference-transaction")),
        (wuji.join("guard.json.mortar-tmp"), root.join("victim-guard-json")),
    ];
    for (link, victim) in &planted {
        fs::write(victim, b"untouched\n").unwrap();
        symlink(victim, link).unwrap();
    }

    guard_install(&git(&root), &refs()).unwrap();

    for (link, victim) in &planted {
        assert_eq!(fs::read(victim).unwrap(), b"untouched\n", "victim {} was overwritten", victim.display());
        assert!(fs::symlink_metadata(link).unwrap().file_type().is_symlink(), "{} was replaced", link.display());
        assert_eq!(fs::read_link(link).unwrap(), *victim);
    }
    assert_eq!(fs::read_to_string(wuji.join("guard.json")).unwrap(), CONFIG);
    assert_eq!(fs::read_to_string(hooks.join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(fs::read_to_string(hooks.join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(hook_mode(&hooks.join("pre-push")), 0o755);
    assert_eq!(hook_mode(&hooks.join("reference-transaction")), 0o755);
    for path in [hooks.join("pre-push"), hooks.join("reference-transaction"), wuji.join("guard.json")] {
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_file(), "{} is not a regular file", path.display());
    }
}

#[test]
fn guard_install_leaves_no_temp_entries_after_clean_install() {
    // Joins Land guard_install/write_replacing -> Gitio common_dir/hooks_path -> real directory contents.
    let (_repo, root) = repo();

    guard_install(&git(&root), &refs()).unwrap();

    assert_eq!(fs::read_to_string(root.join(".git").join("wuji").join("guard.json")).unwrap(), CONFIG);
    for directory in [root.join(".git").join("hooks"), root.join(".git").join("wuji")] {
        for entry in fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            assert!(!path.file_name().unwrap().to_string_lossy().contains(".wuji-tmp"), "temp entry remains: {}", path.display());
        }
    }
}

#[test]
fn guard_install_does_not_reuse_crash_left_fixed_temp() {
    // Joins Land guard_install/write_replacing -> Gitio common_dir/hooks_path -> stale-file preservation.
    let (_repo, root) = repo();
    let hooks = root.join(".git").join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let stale = hooks.join("pre-push.mortar-tmp");
    fs::write(&stale, b"stale\n").unwrap();
    // Windows lacks an exec bit.
    #[cfg(unix)]
    fs::set_permissions(&stale, fs::Permissions::from_mode(0o644)).unwrap();

    guard_install(&git(&root), &refs()).unwrap();

    assert_eq!(fs::read_to_string(hooks.join("pre-push")).unwrap(), PRE_PUSH);
    // Windows lacks an exec bit.
    #[cfg(unix)]
    assert_eq!(hook_mode(&hooks.join("pre-push")), 0o755);
    assert!(fs::symlink_metadata(hooks.join("pre-push")).unwrap().file_type().is_file());
    assert_eq!(fs::read(&stale).unwrap(), b"stale\n");
    // Windows lacks an exec bit.
    #[cfg(unix)]
    assert_eq!(hook_mode(&stale), 0o644);
}
