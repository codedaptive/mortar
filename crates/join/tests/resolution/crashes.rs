use super::*;
use oplog::PidProbe;
use std::os::unix::process::ExitStatusExt;
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, write_git_path_shim, KillPoint};

#[test]
fn killed_after_rebased_to_is_saved_before_the_op_repeats_without_replaying_or_moving_twice() {
    kill_and_repeat("before");
}

#[test]
fn killed_after_the_ref_transaction_recovers_then_finishes_state_cleanup_without_another_move() {
    kill_and_repeat("after");
}

fn kill_and_repeat(mode: &str) {
    let r = Paused::new("none"); r.first();
    fs::write(r.f.repo.path.join(&r.path), b"resolved\n").unwrap();
    let tree = r.caller_tree();
    kill_at_boundary(&r, &tree, mode);
    // The commit the killed resolve saved, checked by the fields resolve must give it: committer date is git's clock.
    let state = r.state_text();
    let (_, after) = state.split_once("\"rebased_to\":\"").unwrap_or_else(|| panic!("no rebased_to saved: {state}"));
    let saved = Oid::parse(&after[..40]).unwrap();
    let info = r.f.git.commit_info(&saved).unwrap();
    assert_eq!(info.tree, r.f.tree(&[(&r.path, b"resolved\n"), ("outside", b"advanced zone work\n"), ("second", b"base second\n")]));
    assert_eq!(info.parents, vec![r.zone.clone()]);
    assert_eq!(info.message, "conflicted message\n");
    assert_eq!(info.author, author("Zoë", "1700000100 -0530"));
    let committer = format!("{}\n", crate::common::git_committer(&r.f.repo.path));
    assert_eq!(r.f.run(&["log", "-1", "--format=%cn <%ce>", saved.as_str()]), committer.as_bytes());
    assert_eq!(r.f.git.read_ref(REQUEST_REF).unwrap(), Some(if mode == "before" { r.tip.clone() } else { saved.clone() }));
    // Saved progress must finish even if markers reappear and a caller tree is unusable: no second replay/read.
    fs::write(r.f.repo.path.join(&r.path), b"<<<<<<< unrelated later local edit\n").unwrap();
    let invalid_tree = Oid::parse(&"f".repeat(40)).unwrap();
    assert_eq!(rebased(r.resolve(&invalid_tree).unwrap(), &r.tip), saved);
    assert_one_rebase(&r, &saved);
    assert_eq!(fs::read(r.f.repo.path.join(&r.path)).unwrap(), b"<<<<<<< unrelated later local edit\n");
    let log = r.log();
    assert!(matches!(r.resolve(&invalid_tree), Err(JoinRunError::NothingToResolve { .. })));
    assert_eq!(r.log(), log);
}

/// Kills a locked resolve worker at `mode`'s boundary and reaps it. `before`: at the first git call naming
/// `--git-common-dir` once the state file holds a `rebased_to` id, so that id is saved and no ref has moved.
/// `after`: right after the worker's first `update-ref`, the resolve's ref transaction (the shim's counter holds
/// one call). Shared by the single-round crash tests and folder_trees.rs's two-round crash test.
pub(super) fn kill_at_boundary(r: &Paused, tree: &Oid, mode: &str) {
    let common = r.f.repo.path.join(".git");
    let shim = common.join("kill-resolve-boundary"); let pid_file = common.join("resolve-worker.pid");
    fs::create_dir_all(&shim).unwrap();
    match mode {
        "before" => write_git_path_shim(&shim, BEFORE_BODY).unwrap(),
        "after" => write_git_path_kill_shim(&shim, 1, KillPoint::After).unwrap(),
        other => panic!("unknown crash mode {other}"),
    };
    let mut command = test_child("resolution::crashes::resolve_crash_worker").unwrap();
    command.env("PATH", path_with_first(&shim)).env("MORTAR_TEST_RESOLVE_REPO", &r.f.repo.path)
        .env("MORTAR_TEST_RESOLVE_TREE", tree.as_str()).env("MORTAR_TEST_RESOLVE_STATE", r.state_path())
        .env("MORTAR_TEST_RESOLVE_PID", &pid_file);
    let output = run_with_kill_gate(&mut command, &common).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    match mode {
        "before" => assert_eq!(fs::read(shim.join("resolve-boundary")).unwrap(), b"before\n"),
        _ => assert_eq!(fs::read(shim.join("git-path-kill-shim.count")).unwrap(), b"x\n"),
    }
    let pid: u32 = fs::read_to_string(pid_file).unwrap().parse().unwrap();
    assert!(!KillPidProbe.pid_alive(pid), "actual worker must be reaped, not merely signalled");
}

/// The `before` shim body for write_git_path_shim: real git for every call until one names `--git-common-dir`
/// while the state file holds a `rebased_to` id; that call never runs. It marks the boundary, kills the worker
/// (its parent) and holds run_with_kill_gate's gate until the worker is reaped, as write_git_path_kill_shim does.
const BEFORE_BODY: &[u8] = br#"worker=$PPID
has_arg --git-common-dir "$@" && grep -qs '"rebased_to":"[0-9a-f]' "$MORTAR_TEST_RESOLVE_STATE" || exec "$real_git" "$@"
printf 'before\n' > "${0%/*}/resolve-boundary"
printf 'armed\n' > "$TESTKIT_GATE_ARMED"
kill -KILL "$worker"
IFS= read -r release < "$TESTKIT_GATE_RELEASE"
[ "$release" = release ] || exit 97
if kill -0 "$worker" 2>/dev/null; then
  printf 'not-reaped\n' > "$TESTKIT_GATE_ACK"
else
  printf 'reaped\n' > "$TESTKIT_GATE_ACK"
fi
"#;

#[test]
#[ignore = "actual SIGKILL resolve worker, invoked and reaped by the crash parents"]
fn resolve_crash_worker() {
    let path = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let repo = path("MORTAR_TEST_RESOLVE_REPO");
    fs::write(path("MORTAR_TEST_RESOLVE_PID"), std::process::id().to_string()).unwrap();
    let git = Git::new(&repo);
    let common = repo.join(".git");
    let tree = Oid::parse(&std::env::var("MORTAR_TEST_RESOLVE_TREE").unwrap()).unwrap();
    with_lock(&git, &common, &LockName::Join(JOIN_ZONE.into()), ACTOR, &KillPidProbe, || {
        oplog::recover(&git, &common).map_err(JoinRunError::Oplog)?;
        join::resolve(&git, &repo, &tree, ACTOR)
    }).unwrap();
    panic!("resolve worker must be killed at the chosen real boundary");
}
