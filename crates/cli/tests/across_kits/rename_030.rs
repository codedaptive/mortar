//! SPEC-oplog, "The rename's move": cli::main_entry/run_join -> join::join_on_base,
//! folders::read_recorded_base/move_folder and snapshot saving; then land::squash_with_commit_hooks,
//! land::land_batch/publish and land::guard_hook through the built ccwuji and actual Git hooks.
//! The legacy wire data is written directly, not obtained from today's constructors/encoders: mr 0.3.0,
//! commit 688574eb2f4a2891c59148b1e9bd0f4e38be3780 (config, folder record, oplog and guard formats).
//! No init, guard install, migration helper or old executable runs between that layout and the new verbs.
use crate::{json::{check, Report}, support::{oid, raw, set_identity, write, OwnDir, CHILD_ENV}};
use gitio::{Git, Oid};
use std::{fs, path::{Path, PathBuf}, process::{Command, Output, Stdio}};
use testkit::{path_with_first, real_git};

const CID: &str = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
const REQUEST: &str = "refs/heads/req/core/task";
const ZONE: &str = "refs/heads/zone/core";
const INTEGRATION: &str = "refs/heads/integration";
const CONFIG: &str = concat!(
    "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",",
    "\"zones\":{\"core\":{\"paths\":[\"src\"]}},\"root_files\":[],\"build_dirs\":[\"target\"],",
    "\"cap_bytes\":104857600,\"floor_bytes\":0,\"formatter\":null}\n"
);
const GUARD: &str = "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n";

#[test]
fn mr_030_repository_joins_lands_and_publishes_with_ccwuji_and_keeps_its_guard() {
    let w = Legacy::new();
    let original = raw(&w.git, &["cat-file", "commit", w.request_tip.as_str()]);
    let old_message = w.git.commit_info(&w.request_tip).unwrap().message;
    assert!(w.common.join("mortar/config.json").is_file());
    assert!(!w.common.join("wuji").exists());
    assert!(raw(&w.git, &["for-each-ref", "refs/wuji/", "refs/wuji-backup/"]).is_empty());

    // First store-reading verb: no preparatory call can hide a missing automatic migration.
    w.run(&w.request, &["join"], "rebased");
    assert!(!w.common.join("mortar").exists());
    assert_eq!(fs::read(w.common.join("wuji/config.json")).unwrap(), CONFIG.as_bytes());
    assert_eq!(fs::read(w.common.join("wuji/guard.json")).unwrap(), GUARD.as_bytes());
    assert_eq!(fs::read(w.common.join("wuji/kept-file")).unwrap(), b"legacy store bytes\n");
    assert!(fs::read(w.common.join("wuji/oplog.jsonl")).unwrap().starts_with(w.old_log.as_bytes()));
    assert!(raw(&w.git, &["for-each-ref", "refs/mortar/", "refs/mortar-backup/"]).is_empty());
    assert_eq!(w.git.read_ref("refs/wuji-backup/old-host/heads/req/core/task").unwrap(), Some(w.request_tip.clone()));
    assert_eq!(raw(&w.git, &["show", "refs/wuji/snap/core/task:src/file"]), b"legacy request work\n");
    for name in ["reference-transaction", "pre-push"] {
        assert_eq!(fs::read(w.common.join("hooks").join(name)).unwrap(),
            format!("#!/bin/sh\nexec ccwuji guard-hook {name} \"$@\"\n").as_bytes());
    }

    let replayed = w.git.read_ref(REQUEST).unwrap().unwrap();
    assert_ne!(replayed, w.request_tip);
    let info = w.git.commit_info(&replayed).unwrap();
    assert_eq!(info.parents, vec![w.zone_tip.clone()]);
    // SPEC-oplog WO-oplog-4: replay preserves the old message; new readers accept its old trailers.
    assert_eq!(info.message, old_message);
    assert_eq!(raw(&w.git, &["cat-file", "commit", w.request_tip.as_str()]), original);
    assert_eq!(fs::read(w.request.join("src/file")).unwrap(), b"legacy request work\n");
    assert_eq!(fs::read(w.request.join("src/upstream")).unwrap(), b"zone contribution\n");
    assert!(raw(&Git::new(&w.request), &["status", "--porcelain"]).is_empty());
    w.run(&w.request, &["join"], "joined");
    assert_eq!(w.git.read_ref(ZONE).unwrap(), Some(replayed));

    let squash = w.run(&w.git.repo, &["squash", "core"], "squashed");
    let commit = squash.text("commit");
    assert!(squash.strings("requests").contains(&"task".to_string()));
    let message = w.git.commit_info(&Oid::parse(commit).unwrap()).unwrap().message;
    assert!(message.lines().any(|line| line == format!("Wuji-Change-Id: {}", squash.text("change_id"))));
    assert!(message.lines().any(|line| line == "Wuji-Zone: core"));
    assert!(!message.contains("Mortar-"), "{message}");
    assert_eq!(w.git.read_ref("refs/wuji/squash/core").unwrap(), Some(Oid::parse(commit).unwrap()));
    assert_eq!(raw(&w.git, &["show", &format!("{commit}:src/file")]), b"legacy request work\n");
    assert_eq!(raw(&w.git, &["show", &format!("{commit}:src/upstream")]), b"zone contribution\n");

    // An otherwise-valid fast-forward must be denied by the migrated, installed transaction hook.
    let before = raw(&w.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let refused = w.process(&real_git(), &w.git.repo,
        &["update-ref", INTEGRATION, commit, w.base.as_str()]).output().unwrap();
    assert!(!refused.status.success(), "direct integration move was allowed: {refused:?}");
    assert!(String::from_utf8_lossy(&refused.stderr).contains(INTEGRATION), "{refused:?}");
    assert_eq!(raw(&w.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), before);
    assert_eq!(w.git.read_ref(INTEGRATION).unwrap(), Some(w.base.clone()));

    // A 0.3.0 config carries no evidence rule, and land and publish refuse a config without one: the operator's
    // explicit "require nothing" rule is written in, by hand as the layout was, before the landing verbs.
    fs::write(w.common.join("wuji/config.json"), CONFIG.replace("\"formatter\":null}", "\"formatter\":null,\"evidence\":{\"land\":[],\"publish\":[]}}")).unwrap();
    // Neither the transaction hook nor pre-push is disabled/reinstalled for the authorised verbs.
    w.run(&w.git.repo, &["land", commit], "landed");
    assert_eq!(w.git.read_ref(INTEGRATION).unwrap(), Some(Oid::parse(commit).unwrap()));
    assert_eq!(w.git.read_ref("refs/heads/main").unwrap(), Some(w.base.clone()));
    assert_eq!(Git::new(&w.bare).read_ref("refs/heads/main").unwrap(), Some(w.base.clone()));
    w.run(&w.git.repo, &["publish"], "published");
    for (git, reference) in [(&w.git, "refs/heads/main"), (&w.git, INTEGRATION),
        (&Git::new(&w.bare), "refs/heads/main")] {
        assert_eq!(git.read_ref(reference).unwrap(), Some(Oid::parse(commit).unwrap()));
        assert_eq!(raw(git, &["show", &format!("{reference}:src/file")]), b"legacy request work\n");
        assert_eq!(raw(git, &["show", &format!("{reference}:src/upstream")]), b"zone contribution\n");
    }
    assert!(!w.common.join("mortar").exists());
    assert!(raw(&w.git, &["for-each-ref", "refs/mortar/", "refs/mortar-backup/"]).is_empty());
}

struct Legacy {
    git: Git, common: PathBuf, request: PathBuf, bare: PathBuf,
    base: Oid, request_tip: Oid, zone_tip: Oid, old_log: String,
    _owned: OwnDir, tmp: OwnDir,
}

impl Legacy {
    fn new() -> Self {
        let owned = OwnDir::new();
        let main = owned.0.join("main");
        testkit::raw_git(&owned.0, &["init", "-q", "--initial-branch=main", main.to_str().unwrap()], &Default::default());
        set_identity(&main);
        let git = Git::new(&main);
        write(&main, "src/file", b"base\n");
        raw(&git, &["add", "-A"]); raw(&git, &["commit", "-qm", "base"]);
        let base = oid(&raw(&git, &["rev-parse", "HEAD"]));
        let common = git.common_dir().unwrap();
        raw(&git, &["branch", "integration"]);
        let request = owned.0.join("request"); let zone = owned.0.join("zone");
        for (path, branch) in [(&zone, "zone/core"), (&request, "req/core/task")] {
            raw(&git, &["worktree", "add", "-q", "-b", branch, path.to_str().unwrap(), base.as_str()]);
            raw(&Git::new(path), &["sparse-checkout", "set", "--cone", "src"]);
        }
        let record = |kind: &str, request: &str| {
            let parent = if kind == "request" { "\"zone/core\"" } else { "null" };
            format!("{{\"kind\":\"{kind}\",\"zone\":\"core\",\"request\":{request},\"base\":\"{base}\",\"work_order_paths\":[\"src\"],\"needed_paths\":[],\"parent\":{parent}}}\n")
        };
        for (path, kind, name) in [(&zone, "zone", "null"), (&request, "request", "\"task\"")] {
            let dir = Git::new(path).git_dir(path).unwrap();
            fs::write(dir.join("mortar-folder.json"), record(kind, name)).unwrap();
        }
        write(&request, "src/file", b"legacy request work\n");
        let local = Git::new(&request);
        raw(&local, &["add", "-A"]);
        raw(&local, &["commit", "-qm", &format!("legacy request\n\nMortar-Change-Id: {CID}\nMortar-Request: task\nMortar-Zone: core\n")]);
        let request_tip = oid(&raw(&local, &["rev-parse", "HEAD"]));
        write(&zone, "src/upstream", b"zone contribution\n");
        let zone_git = Git::new(&zone);
        raw(&zone_git, &["add", "-A"]); raw(&zone_git, &["commit", "-qm", "zone advanced"]);
        let zone_tip = oid(&raw(&zone_git, &["rev-parse", "HEAD"]));
        for reference in ["refs/mortar/snap/core/task", "refs/mortar-backup/old-host/heads/req/core/task"] {
            raw(&git, &["update-ref", reference, request_tip.as_str()]);
        }
        let bare = owned.0.join("origin.git");
        raw(&git, &["init", "-q", "--bare", "--initial-branch=main", bare.to_str().unwrap()]);
        raw(&git, &["remote", "add", "origin", bare.to_str().unwrap()]);
        raw(&git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
        raw(&git, &["checkout", "-q", "--detach"]);

        let old_log = ["intent", "done"].map(|phase| {
            let result = if phase == "done" { ",\"result\":{\"outcome\":\"moved\"}" } else { "" };
            format!("{{\"op_id\":\"legacy-save\",\"key\":\"legacy-save\",\"kind\":\"save\",\"actor\":\"core/task\",\"reason\":\"legacy request\",\"at\":1763030400,\"phase\":\"{phase}\",\"moves\":[{{\"ref\":\"{REQUEST}\",\"old\":\"{base}\",\"new\":\"{request_tip}\"}}]{result}}}\n")
        }).concat();
        fs::create_dir_all(common.join("mortar/locks")).unwrap();
        for (name, bytes) in [("config.json", CONFIG), ("guard.json", GUARD),
            ("oplog.jsonl", old_log.as_str()), ("kept-file", "legacy store bytes\n")] {
            fs::write(common.join("mortar").join(name), bytes).unwrap();
        }
        for name in ["reference-transaction", "pre-push"] {
            let path = common.join("hooks").join(name);
            fs::write(&path, format!("#!/bin/sh\nexec mortar guard-hook {name} \"$@\"\n")).unwrap();
            // Git for Windows runs shebang hooks without a Unix executable mode bit.
            #[cfg(unix)] {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        Self { git, common, request, bare, base, request_tip, zone_tip, old_log, _owned: owned, tmp: OwnDir::new() }
    }

    fn process(&self, program: &Path, cwd: &Path, words: &[&str]) -> Command {
        let mut c = Command::new(program);
        c.current_dir(cwd).env_clear().envs(CHILD_ENV)
            .env("PATH", path_with_first(Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap()))
            .env("HOME", &self._owned.0).env("USERPROFILE", &self._owned.0)
            .env("TMPDIR", &self.tmp.0)
            .env("TMP", &self.tmp.0).env("TEMP", &self.tmp.0).env("CODETEAM_SESSION", "rename-rit")
            .args(words).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c
    }

    fn run(&self, cwd: &Path, words: &[&str], outcome: &str) -> Report {
        let mut command = self.process(Path::new(env!("CARGO_BIN_EXE_ccwuji")), cwd, &["--json"]);
        // Join reads its actor from the migrated folder record; landing verbs take an explicit actor.
        if words[0] != "join" { command.args(["--actor", "rename-rit"]); }
        let output: Output = command.args(words).output().unwrap();
        check(output, words[0], 0, outcome)
    }
}
