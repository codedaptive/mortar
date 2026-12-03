//! `ccwuji folder remove`: a joined, saved request folder removed with its branch and snapshot ref; unsaved work,
//! remaining attempts, a zone folder and an attempt folder with an unborn HEAD each refused with nothing removed.
//! Drives the ccwuji binary against real git and the crates below cli; the cli lane owns it.
//! Tests to write (not written here):
//! - a file the snapshot cap refuses counts as unsaved: exit 3, the cli's facts naming the file and the cap
//!   (cli with snapshot's folder_saved_state);
//! - a request not joined (NotJoined) and a snapshot ref moved under the op (RemovedRefsLeft): the cli's why and
//!   next, never folders' FolderError Display text;
//! - a join-<zone> lock held by a live pid: exit 4 naming the holder's pid, host and since (cli with oplog's locks).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::support::{Config, OwnDir, ZoneConfig, write_fixture_config, CHILD_ENV};
use folders::{FolderSetup, SweepEstimate, SystemFreeDisk};
use gitio::{Git, Oid};
use oplog::{KillPidProbe, OpRecord};
use testkit::{raw_git, RawGitOpts, TestRepo};

const ACTOR: &str = "harness";
const REQUEST: &str = "refs/heads/req/core/task";

/// The request's snapshot ref, named by folders' own builder.
fn snap() -> String {
    folders::plan::snap_ref("core", "task").unwrap()
}

struct Fixture {
    repo: TestRepo,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    tmp: OwnDir,
    git: Git,
    common: PathBuf,
    request: PathBuf,
    request_tip: Oid,
    snap: Oid,
}

impl Fixture {
    /// zone/core at a commit holding Cargo.toml, src/a/a.txt and src/b/b.txt; request folder core/task on src/a and
    /// Cargo.toml, saved by `ccwuji save` with nothing changed, so its branch is still the zone's tip (joined).
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let tmp = OwnDir::new();
        let git = Git::new(&repo.path);
        fs::create_dir_all(repo.path.join("src/a")).unwrap();
        fs::create_dir_all(repo.path.join("src/b")).unwrap();
        fs::write(repo.path.join("Cargo.toml"), b"[workspace]\n").unwrap();
        fs::write(repo.path.join("src/a/a.txt"), b"a\n").unwrap();
        fs::write(repo.path.join("src/b/b.txt"), b"b\n").unwrap();
        raw_git(&repo.path, &["add", "-A"], &RawGitOpts::default());
        raw_git(&repo.path, &["commit", "-qm", "base"], &RawGitOpts::default());
        let base = git.rev_parse("HEAD").unwrap().unwrap();
        raw_git(&repo.path, &["branch", "zone/core", base.as_str()], &RawGitOpts::default());
        let common = git.common_dir().unwrap();
        write_fixture_config(&git.repo, &Config {
            origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src/a".into()] })]),
            root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: snapshot::DEFAULT_SIZE_CAP,
            floor_bytes: 0, formatter: None,
        }).unwrap();
        let request = repo.path.join("request-folder");
        oplog::recover(&git, &common).unwrap();
        folders::make_request_folder(&setup(&git, &request), "core", "task", &paths()).unwrap();
        let saved = command(&repo.path, &tmp.0, &request).args(["save", "Start the task"]).output().unwrap();
        assert!(saved.status.success(), "fixture save: {}", text(&saved));
        let request_tip = git.read_ref(REQUEST).unwrap().unwrap();
        assert_eq!(request_tip, base, "a save with nothing changed keeps the request at the zone's tip");
        let snap = git.read_ref(&snap()).unwrap().unwrap();
        Self { repo, tmp, git, common, request, request_tip, snap }
    }

    /// `ccwuji --actor harness --json folder remove <path>`, run in the repository's main checkout.
    fn remove(&self, path: &Path) -> Output {
        command(&self.repo.path, &self.tmp.0, &self.repo.path)
            .args(["--actor", ACTOR, "--json", "folder", "remove", path.to_str().unwrap()]).output().unwrap()
    }

    /// The request folder, its branch and its snapshot ref are as the fixture left them.
    fn assert_request_untouched(&self, out: &str) {
        assert!(self.request.join("src/a/a.txt").exists(), "{out}");
        assert_eq!(self.git.read_ref(REQUEST).unwrap(), Some(self.request_tip.clone()), "{out}");
        assert_eq!(self.git.read_ref(&snap()).unwrap(), Some(self.snap.clone()), "{out}");
    }
}

fn paths() -> Vec<String> {
    vec!["src/a".into(), "Cargo.toml".into()]
}

fn setup<'a>(git: &'a Git, path: &Path) -> FolderSetup<'a> {
    FolderSetup {
        git, path: path.into(), floor_bytes: 0, sweep: SweepEstimate { bytes: 0, reason: None },
        disk: &SystemFreeDisk, pids: &KillPidProbe, actor: "fixture".into(),
    }
}

fn command(root: &Path, tmp: &Path, cwd: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command.current_dir(cwd).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", tmp)
        .env("TMP", tmp).env("TEMP", tmp)
        .env("CODETEAM_SESSION", "folder-remove-test").stdin(Stdio::null());
    command
}

fn text(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

/// The string member `key` of the one JSON report on stdout; outcome and next come before any member a verb adds.
fn member(output: &Output, key: &str) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let tag = format!("\"{key}\":\"");
    let at = stdout.find(&tag).unwrap_or_else(|| panic!("no {key} in: {stdout}")) + tag.len();
    oplog::parse_json_string(&stdout, at).unwrap().0
}

/// A harness verb's next step is never aimed at an agent: it names no agent verb and asks no agent to
/// run anything.
fn assert_harness_next(next: &str) {
    for agent_verb in ["ccwuji save", "ccwuji join", "ccwuji need", "ccwuji resolve", "ccwuji status"] {
        assert!(!next.contains(agent_verb), "next names an agent verb: {next}");
    }
    assert!(!next.contains("agent run"), "next is aimed at an agent: {next}");
}

fn ops(common: &Path) -> Vec<OpRecord> {
    oplog::read_op_log(common).unwrap().records
}

#[test]
fn a_joined_saved_request_folder_is_removed_with_its_branch_and_snapshot_ref() {
    let fx = Fixture::new();
    let before = ops(&fx.common).len();
    let removed = fx.remove(&fx.request);
    let out = text(&removed);
    assert_eq!(removed.status.code(), Some(0), "{out}");
    assert_eq!(member(&removed, "outcome"), "removed", "{out}");
    let next = member(&removed, "next");
    assert_eq!(next, "nothing more for this request", "{out}");
    assert_harness_next(&next);
    assert!(!fx.request.exists(), "{out}");
    assert_eq!(fx.git.worktree_list().unwrap().len(), 1, "only the main checkout is left: {out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None, "{out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), None, "{out}");
    let all = ops(&fx.common);
    let logged = &all[before..];
    assert!(logged.iter().any(|r| r.kind == "folder-remove"), "no folder-remove op: {logged:?}\n{out}");
    for record in logged {
        assert_eq!(record.actor, ACTOR, "op {} ({}) logged by another actor: {out}", record.op_id, record.kind);
    }
}

#[test]
fn a_request_folder_with_unsaved_work_is_refused_and_nothing_is_removed() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/a/a.txt"), b"unsaved\n").unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.remove(&fx.request);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert_eq!(next, "repeat once the folder's work is saved", "{out}");
    assert_harness_next(&next);
    fx.assert_request_untouched(&out);
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"unsaved\n", "{out}");
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn a_request_folder_with_attempts_left_is_refused_naming_keep_and_drop() {
    let fx = Fixture::new();
    let tries = fx.repo.path.join("tries");
    oplog::recover(&fx.git, &fx.common).unwrap();
    folders::make_attempts(&setup(&fx.git, &tries), "core", "task", &paths(), 1).unwrap();
    let try_branch = fx.git.read_ref("refs/heads/try/core/task/1").unwrap();
    assert!(try_branch.is_some());
    let before = ops(&fx.common).len();
    let refused = fx.remove(&fx.request);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert!(next.contains("ccwuji folder keep"), "{out}");
    assert!(next.contains("ccwuji folder drop"), "{out}");
    assert_harness_next(&next);
    fx.assert_request_untouched(&out);
    assert!(tries.join("try-1").exists(), "{out}");
    assert_eq!(fx.git.read_ref("refs/heads/try/core/task/1").unwrap(), try_branch, "{out}");
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn attempt_unborn_head_remove_refuses_with_try_branch_next() {
    let fx = Fixture::new();
    let tries = fx.repo.path.join("tries");
    oplog::recover(&fx.git, &fx.common).unwrap();
    folders::make_attempts(&setup(&fx.git, &tries), "core", "task", &paths(), 1).unwrap();
    let attempt = tries.join("try-1");
    raw_git(&attempt, &["checkout", "--orphan", "unborn-test"], &RawGitOpts::default());
    let branch = fx.git.read_ref("refs/heads/try/core/task/1").unwrap();
    assert!(branch.is_some());
    let r = crate::json::check(fx.remove(&attempt), "folder", 3, "refused");
    assert_eq!(r.text("owner"), "the folder's HEAD");
    assert_eq!(r.strings("lines"), &[format!("HEAD of the folder {} has no commit", attempt.display())]);
    assert!(attempt.exists());
    assert_eq!(fx.git.read_ref("refs/heads/try/core/task/1").unwrap(), branch);
    assert_eq!(r.text("next"), "check out the branch try/core/task/1 in the attempt's folder, then repeat the same command");
}

#[test]
fn a_zone_folder_is_refused_and_nothing_is_removed() {
    let fx = Fixture::new();
    let zone = fx.repo.path.join("zone-folder");
    oplog::recover(&fx.git, &fx.common).unwrap();
    folders::make_zone_folder(&setup(&fx.git, &zone), "core", &paths(), None).unwrap();
    let zone_tip = fx.git.read_ref("refs/heads/zone/core").unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.remove(&zone);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    assert_harness_next(&member(&refused, "next"));
    assert!(zone.join("src/a/a.txt").exists(), "{out}");
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), zone_tip, "{out}");
    fx.assert_request_untouched(&out);
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}
