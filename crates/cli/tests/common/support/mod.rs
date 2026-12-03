use crate::json::{check, Report};
mod hook_script;
// Only the hook tests' targets call it (across_kits, folder_runs, land_runs, save_join_runs); the other targets that
// share this module (guard_runs, log_restore_runs, rename_runs, resolve_runs, status_need_runs) do not.
#[allow(unused_imports)]
pub use hook_script::write_hook;
mod fixture_config;
pub mod fixture_partners;
mod fixture_formatter;
mod fixture_plain;
mod fixture_zone;
mod child_env;
pub use child_env::CHILD_ENV;
mod pass_testkit_real_git;
// The kill-shim tests' targets call it (folder_runs, log_restore_runs, status_need_runs, across_kits); the other
// targets that share this module (guard_runs, land_runs, rename_runs, resolve_runs, save_join_runs) do not.
#[allow(unused_imports)]
pub use pass_testkit_real_git::pass_testkit_real_git;
mod set_identity;
pub use set_identity::set_identity;
mod stdin;
pub use stdin::stdin;
mod write_fixture_config;
mod write_fixture_rule;
pub use fixture_config::FixtureConfig as Config;
pub use fixture_formatter::FixtureFormatter as FormatterConfig;
pub use fixture_zone::FixtureZone as ZoneConfig;
pub use write_fixture_config::write_fixture_config;
// Only the evidence tests' targets call it (guard_runs, land_runs); the other targets that share this module do not.
#[allow(unused_imports)]
pub use write_fixture_rule::write_fixture_rule;
use folders::{FolderSetup, SweepEstimate, SystemFreeDisk};
use gitio::{Git, Oid};
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, process::{Command, Output, Stdio}, sync::atomic::{AtomicU64, Ordering}};
use testkit::{raw_git, RawGitOpts};

pub const REQUEST: &str = "refs/heads/req/core/task";
pub const ZONE: &str = "refs/heads/zone/core";
pub const SNAP: &str = "refs/wuji/snap/core/task";

pub struct Fixture {
    pub root: PathBuf, pub git: Git, pub common: PathBuf, pub request: PathBuf, pub zone: PathBuf,
    pub base: Oid, pub init_args: Config, _owned: OwnDir,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    pub tmp: OwnDir,
}
impl Fixture {
    pub fn new() -> Self {
        let (owned, git, base) = main_repo(); let root = owned.0.clone(); let common = git.common_dir().unwrap();
        let request = root.join("request"); let zone = root.join("zone"); let paths = zone_paths();
        oplog::recover(&git, &common).unwrap();
        folders::make_zone_folder(&setup(&git, &zone), "core", &paths, Some(&base)).unwrap();
        oplog::recover(&git, &common).unwrap();
        folders::make_request_folder(&setup(&git, &request), "core", "task", &paths).unwrap();
        let init_args = configure_main(&git);
        Self { root, git, common, request, zone, base, init_args, _owned: owned, tmp: OwnDir::new() }
    }
    pub fn command(&self, cwd: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
        c.current_dir(cwd).env_clear().envs(CHILD_ENV)
            .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", &self.root).env("USERPROFILE", &self.root).env("TMPDIR", &self.tmp.0)
            .env("TMP", &self.tmp.0).env("TEMP", &self.tmp.0)
            .env("CODETEAM_SESSION", "harness").args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c
    }
    pub fn app(&self, args: &[&str]) -> Output { self.command(&self.request, args).output().unwrap() }
    pub fn report(&self, args: &[&str], verb: &str, exit: i32, outcome: &str) -> Report { check(self.app(args), verb, exit, outcome) }
    pub fn configure(&self, config: &Config) { write_fixture_config(&self.git.repo, config).unwrap(); }
    /// Read the binary's status; each caller pins the relevant public fields and keeps its raw-state oracle.
    pub fn status(&self) -> Report { crate::json::read(self.app(&["--json", "status"]), "status", 0) }
    /// Audit the last real Done record moving this fixture's request, without cli's pending-move detector.
    pub fn last_move(&self) -> oplog::ValuedRecord {
        oplog::read_valued_log(&self.common).unwrap().records.into_iter().rev().find(|r| {
            r.record.phase == oplog::OpPhase::Done && r.record.moves.iter().any(|m| m.refname == REQUEST)
        }).expect("a real request move in this fixture")
    }
    pub fn local(&self) -> Git { Git::new(self.request.clone()) }
    pub fn head(&self) -> Oid { self.git.read_ref(REQUEST).unwrap().unwrap() }
    pub fn records(&self) -> Vec<oplog::OpRecord> { oplog::read_op_log(&self.common).unwrap().records }
    pub fn log(&self) -> Option<Vec<u8>> { fs::read(oplog::oplog_path(&self.common)).ok() }
    pub fn lock_path(&self) -> PathBuf { self.common.join("wuji/locks/join-core.lock") }
    pub fn write(&self, path: &str, bytes: &[u8]) { write(&self.request, path, bytes); }
    pub fn blob(&self, object: &Oid, path: &str) -> Vec<u8> { raw(&self.git, &["show", &format!("{object}:{path}")]) }
    pub fn save_topic(&self) -> Oid {
        self.write("src/file", b"topic work\n"); self.report(&["--json", "save", "Save topic"], "save", 0, "saved"); self.head()
    }
    pub fn advance_zone(&self, conflict: bool) -> Oid {
        let edits: &[(&str, &[u8])] = if conflict { &[("src/file", b"zone work\n")] } else { &[("src/upstream", b"upstream work\n")] };
        let next = self.commit(&self.base, edits, "zone advanced\n");
        raw(&self.git, &["update-ref", ZONE, next.as_str()]); next
    }
    pub fn commit(&self, parent: &Oid, edits: &[(&str, &[u8])], message: &str) -> Oid {
        let repo = &self.git.repo;
        let index = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), self.common.join("validation-oracle-index").into())], ..Default::default() };
        raw_git(repo, &["read-tree", parent.as_str()], &index);
        for (path, bytes) in edits {
            let id = oid(&raw_git(repo, &["hash-object", "-w", "--stdin"], &stdin(bytes)).stdout);
            raw_git(repo, &["update-index", "--add", "--cacheinfo", "100644", id.as_str(), path], &index);
        }
        let tree = oid(&raw_git(repo, &["write-tree"], &index).stdout);
        oid(&raw_git(repo, &["commit-tree", tree.as_str(), "-p", parent.as_str()], &stdin(message.as_bytes())).stdout)
    }
    pub fn pending_rebase(&self) -> (Oid, Oid, Oid) {
        let old = self.save_topic(); let zone = self.advance_zone(false);
        let answer = with_lock(&self.git, &self.common, &LockName::Join("core".into()), "validation-setup-rebase", &KillPidProbe, || {
            oplog::recover(&self.git, &self.common).map_err(join::JoinRunError::Oplog)?;
            join::join(&self.git, &self.request, "core", REQUEST, "core/task")
        });
        let answer = match answer { Ok(a) => a, Err(HeldLockError::Work(e)) => panic!("setup rebase: {e:?}"), Err(e) => panic!("setup lock: {e:?}") };
        let join::JoinAnswer::Rebased { from, to, folder_tree: None, .. } = answer else { panic!("expected plain rebase") };
        assert_eq!(from, old); assert!(!self.request.join("src/upstream").exists());
        (old, to, zone)
    }
    pub fn observe(&self) -> (Vec<u8>, Vec<u8>, Option<Vec<u8>>, Vec<u8>) {
        (raw(&self.git, &["for-each-ref", "--format=%(refname) %(objectname)"]),
         raw(&self.local(), &["ls-files", "--stage", "-z"]), self.log(), fs::read(self.request.join("src/file")).unwrap())
    }
}
/// The main repository, with an identity in its own config, and its base commit, shared by every constructor.
fn main_repo() -> (OwnDir, Git, Oid) {
    let owned = OwnDir::new(); let main = owned.0.join("main");
    raw_git(&owned.0, &["init", "-q", "--initial-branch=main", main.to_str().unwrap()], &RawGitOpts::default());
    set_identity(&main);
    let git = Git::new(main);
    write(&git.repo, "root.txt", b"root\n"); write(&git.repo, "src/file", b"base\n"); write(&git.repo, "sub/keep", b"keep\n");
    raw(&git, &["add", "-A"]); raw(&git, &["commit", "-qm", "base"]);
    let base = git.rev_parse("HEAD").unwrap().unwrap();
    (owned, git, base)
}
fn zone_paths() -> Vec<String> { vec!["src".into(), "sub".into()] }
/// Write the fixture's config (zone "core" over src and sub) into the main repository and return it.
fn configure_main(git: &Git) -> Config {
    let config = Config { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([("core".into(), ZoneConfig { paths: zone_paths() })]), root_files: vec!["root.txt".into()],
        build_dirs: vec!["d/".into()], cap_bytes: snapshot::DEFAULT_SIZE_CAP, floor_bytes: 0, formatter: None };
    write_fixture_config(&git.repo, &config).unwrap();
    config
}
pub fn setup<'a>(git: &'a Git, path: &Path) -> FolderSetup<'a> {
    FolderSetup { git, path: path.into(), floor_bytes: 0, sweep: SweepEstimate { bytes: 0, reason: None }, disk: &SystemFreeDisk, pids: &KillPidProbe, actor: "validation-fixture".into() }
}
/// `git <args>` in `git`'s repository (testkit's raw_git), its stdout; it panics with git's stderr when git fails.
pub fn raw(git: &Git, args: &[&str]) -> Vec<u8> { raw_git(&git.repo, args, &RawGitOpts::default()).stdout }
pub fn oid(bytes: &[u8]) -> Oid { Oid::parse(std::str::from_utf8(bytes).unwrap().trim_end()).unwrap() }
pub fn write(root: &Path, name: &str, bytes: &[u8]) { let path = root.join(name); fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, bytes).unwrap(); }
// An exec bit: the file is run directly as a program, which Windows does by extension, not by a mode bit.
#[cfg(unix)]
pub fn script(path: &Path, bytes: &[u8]) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, bytes).unwrap(); fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}
pub struct OwnDir(pub PathBuf);
impl OwnDir {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!("wuji-cli-validation-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) { Ok(()) => return Self(gitio::git_path(&path.canonicalize().unwrap())), Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue, Err(e) => panic!("temp directory: {e}") }
        }
    }
}
impl Drop for OwnDir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
