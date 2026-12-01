//! Public join::replay with real git, and join::join. The native replay path runs on every platform whose git has it; on Unix a git
//! shim on PATH also forces the fallback path and traces which path ran.
use gitio::{Git, Oid, Person, ReplayOutcome};
use join::{replay, JoinError, ReplayResult};
use std::{ffi::OsString, fs, path::PathBuf};
use testkit::{raw_git, RawGitOpts, TestRepo};
// Windows lacks an exec-bit #!/bin/sh git on PATH: these run the child whose PATH starts with the shim.
#[cfg(unix)]
use {std::process::Command, testkit::{path_with_first, test_child, write_git_path_shim}};

/// Whether the shim traced the replay path, so the route can be asserted.
const TRACED: bool = cfg!(unix); // Windows lacks an exec-bit #!/bin/sh git on PATH: no shim traces the route

mod common;
mod overlap;
mod resolution;

#[test]
fn clean_replay_keeps_each_author_message_and_trailer_and_moves_no_ref_on_either_path() {
    // Joins join::replay -> native replay or merge_tree/commit_info/commit_tree -> real commit chain.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let first_message = "first change\n\nbody\n\nMortar-Change-Id: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nMortar-Request: request-1\nMortar-Zone: topic\n";
        let second_message = "second change\n\nsecond body\n\nMortar-Request: request-1\nMortar-Zone: topic\nCustom-Trailer: preserve me\n";
        let first_author = author("Zoë Ångström", "1700000100 -0530");
        let second_author = author("Second Author", "1700000200 +0930");
        let first_tree = f.tree(&[("file", b"topic\n")]);
        let first = f.commit(&first_tree, std::slice::from_ref(&base), first_message, &first_author);
        let second_tree = f.tree(&[("file", b"topic\n"), ("second", b"second payload\n")]);
        let tip = f.commit(&second_tree, &[first], second_message, &second_author);
        let onto_tree = f.tree(&[("file", b"base\n"), ("upstream", b"upstream payload\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000300 +0000"));
        f.anchor(&onto, &tip);
        let before = f.state();
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        let new_tip = match runner.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, fallback={fallback}: {other:?}"),
        };
        let second_info = f.git.commit_info(&new_tip).unwrap();
        assert_eq!(second_info.message, second_message);
        assert_eq!(second_info.author, second_author);
        assert_eq!(second_info.parents.len(), 1);
        let first_info = f.git.commit_info(&second_info.parents[0]).unwrap();
        assert_eq!(first_info.message, first_message);
        assert_eq!(first_info.author, first_author);
        assert_eq!(first_info.parents, vec![onto]);
        assert_eq!(first_info.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"upstream payload\n")]));
        assert_eq!(second_info.tree, f.tree(&[("file", b"topic\n"), ("second", b"second payload\n"), ("upstream", b"upstream payload\n")]));
        assert_ne!(new_tip, tip);
        f.assert_state(&before);
        if TRACED { assert_path(&trace, fallback, false); }
    }
}

#[test]
fn conflict_names_the_original_commit_replayed_tip_remaining_commits_tree_and_files_on_both_paths() {
    // Joins native conflict -> join fallback detail, or forced fallback -> exact public conflict result.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("log.txt", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let first_tree = f.tree(&[("log.txt", b"base\n"), ("clean", b"first replayed\n")]);
        let first = f.commit(&first_tree, std::slice::from_ref(&base), "clean first\n", &author("First", "1700000100 +0000"));
        let bad_tree = f.tree(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n")]);
        let bad = f.commit(&bad_tree, &[first], "conflict second\n", &author("Second", "1700000200 +0000"));
        let last_tree = f.tree(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n"), ("later", b"must wait\n")]);
        let last = f.commit(&last_tree, std::slice::from_ref(&bad), "remaining third\n", &author("Third", "1700000300 +0000"));
        let onto_tree = f.tree(&[("log.txt", b"onto\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        f.anchor(&onto, &last);
        let before = f.state();
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        match runner.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
                assert_eq!(commit, bad);
                assert_eq!(remaining, vec![last]);
                assert_eq!(files, vec![PathBuf::from("log.txt")]);
                let replayed = f.git.commit_info(&replayed_tip).unwrap();
                assert_eq!(replayed.parents, vec![onto]);
                assert_eq!(replayed.message, "clean first\n");
                assert_eq!(replayed.tree, f.tree(&[("log.txt", b"onto\n"), ("clean", b"first replayed\n")]));
                let content = String::from_utf8(f.blob(&tree, "log.txt")).unwrap();
                assert!(content.contains("<<<<<<<") && content.contains("=======") && content.contains(">>>>>>>"), "{content}");
                assert!(content.contains("onto\n") && content.contains("topic\n"), "{content}");
                assert_eq!(f.blob(&tree, "clean"), b"first replayed\n");
                assert_eq!(f.names(&tree), b"clean\0log.txt\0");
            }
            other => panic!("expected named conflict, fallback={fallback}: {other:?}"),
        }
        f.assert_state(&before);
        if TRACED { assert_path(&trace, fallback, true); }
    }
}

#[test]
fn union_driver_is_read_from_onto_not_the_conflicting_worktree_attributes_on_both_paths() {
    // Joins join's onto attribute source -> native replay/merge-tree union -> exact result, untouched worktree.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("log.txt", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let topic_tree = f.tree(&[("log.txt", b"topic\n")]);
        let topic = f.commit(&topic_tree, std::slice::from_ref(&base), "topic\n\nMortar-Request: request-1\n", &author("Topic", "1700000100 -0530"));
        let onto_tree = f.tree(&[("log.txt", b"onto\n"), (".gitattributes", b"log.txt merge=union\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto union\n", &author("Upstream", "1700000200 +0000"));
        f.anchor(&onto, &topic);
        fs::write(f.repo.path.join(".gitattributes"), b"log.txt -merge\n").unwrap();
        assert_eq!(f.run(&["check-attr", "merge", "--", "log.txt"]), b"log.txt: merge: unset\n");
        let before = f.state();
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        let new = match runner.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Clean(id) => id,
            other => panic!("onto union must win over working-tree -merge: {other:?}"),
        };
        let info = f.git.commit_info(&new).unwrap();
        assert_eq!(info.parents, vec![onto]);
        assert_eq!(info.tree, f.tree(&[("log.txt", b"onto\ntopic\n"), (".gitattributes", b"log.txt merge=union\n")]));
        assert_eq!(f.blob(&new, "log.txt"), b"onto\ntopic\n");
        assert_eq!(info.author, author("Topic", "1700000100 -0530"));
        assert_eq!(info.message, "topic\n\nMortar-Request: request-1\n");
        assert_eq!(fs::read(f.repo.path.join(".gitattributes")).unwrap(), b"log.txt -merge\n");
        f.assert_state(&before);
        if TRACED { assert_path(&trace, fallback, false); }
    }
}

#[test]
fn missing_onto_is_typed_refusal_before_any_merge_replay_or_commit_on_both_paths() {
    // Joins join's early onto check -> real object lookup -> no attempted replay/merge/commit and no ref movement.
    for fallback in [false, true] {
        let f = Fixture::new();
        let contents = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&contents, &[], "base\n", &author("Base", "1700000000 +0000"));
        let tip = f.commit(&contents, std::slice::from_ref(&base), "topic\n", &author("Topic", "1700000100 +0000"));
        f.anchor(&base, &tip);
        let missing = Oid::parse(&"0".repeat(40)).unwrap();
        let before = f.state();
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        assert_eq!(runner.replay(&base, "refs/heads/topic", &missing).unwrap_err(), format!("{:?}", JoinError::OntoMissing(missing)));
        if TRACED { assert!(fs::read_to_string(trace).unwrap_or_default().is_empty()); }
        f.assert_state(&before);
    }
}

// Both paths agree on empty commits. git 2.56.0's replay drops a commit its onto already
// holds and keeps a commit that was empty at its source; the commit-by-commit fallback must give the same chain.

#[test]
fn emptied_commit_drops_and_already_empty_source_commit_is_kept_on_both_paths() {
    // Joins replay -> native replay (unless it kept C1) or merge_tree/commit_tree -> one chain: C1 dropped, C2 kept
    // empty, C3 on top.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let emptied = f.commit(&onto_tree, std::slice::from_ref(&base), "emptied by onto\n", &author("First", "1700000100 +0000"));
        let empty_source = f.commit(&onto_tree, &[emptied], "empty at source\n", &author("Second", "1700000200 +0000"));
        let third_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")]);
        let third = f.commit(&third_tree, &[empty_source], "real third\n", &author("Third", "1700000300 +0000"));
        f.anchor(&onto, &third);
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        let extra = TRACED && !fallback && native_kept_extra(&f, &base, &onto, 2);
        let before = f.state();
        let tip = match runner.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, fallback={fallback}: {other:?}"),
        };
        let tip_info = f.git.commit_info(&tip).unwrap();
        assert_eq!(tip_info.message, "real third\n", "fallback={fallback}");
        assert_eq!(tip_info.author, author("Third", "1700000300 +0000"), "fallback={fallback}");
        assert_eq!(tip_info.tree, f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")]), "fallback={fallback}");
        assert_eq!(tip_info.parents.len(), 1, "fallback={fallback}");
        let kept = f.git.commit_info(&tip_info.parents[0]).unwrap();
        assert_eq!(kept.message, "empty at source\n", "fallback={fallback}");
        assert_eq!(kept.author, author("Second", "1700000200 +0000"), "fallback={fallback}");
        assert_eq!(kept.tree, f.tree(&[("file", b"base\n"), ("u", b"shared\n")]), "fallback={fallback}");
        assert_eq!(kept.parents, vec![onto.clone()], "emptied commit must be dropped, fallback={fallback}");
        f.assert_state(&before);
        if TRACED { assert_emptied_route(&trace, fallback, true, extra); }
    }
}

#[test]
fn range_of_only_an_emptied_commit_replays_to_onto_on_both_paths() {
    // Joins replay -> native replay's update to onto (the fallback when native kept the emptied commit), or the
    // fallback's drop of the one emptied commit.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let emptied = f.commit(&onto_tree, std::slice::from_ref(&base), "emptied by onto\n", &author("First", "1700000100 +0000"));
        f.anchor(&onto, &emptied);
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        let extra = TRACED && !fallback && native_kept_extra(&f, &base, &onto, 0);
        let before = f.state();
        assert_eq!(runner.replay(&base, "refs/heads/topic", &onto).unwrap(), ReplayResult::Clean(onto.clone()), "fallback={fallback}");
        f.assert_state(&before);
        if TRACED { assert_emptied_route(&trace, fallback, false, extra); }
    }
}

#[test]
fn emptied_last_commit_leaves_the_replayed_previous_commit_as_tip_on_both_paths() {
    // Joins replay -> native (the fallback when native kept the emptied commit) or fallback: a final commit onto
    // already holds adds nothing to the chain.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let first_tree = f.tree(&[("file", b"base\n"), ("t", b"topic\n")]);
        let first = f.commit(&first_tree, std::slice::from_ref(&base), "real first\n", &author("First", "1700000100 +0000"));
        let last_tree = f.tree(&[("file", b"base\n"), ("t", b"topic\n"), ("u", b"shared\n")]);
        let last = f.commit(&last_tree, &[first], "emptied last\n", &author("Second", "1700000200 +0000"));
        f.anchor(&onto, &last);
        let Some((runner, trace)) = f.runner(fallback) else { continue };
        let extra = TRACED && !fallback && native_kept_extra(&f, &base, &onto, 1);
        let before = f.state();
        let tip = match runner.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, fallback={fallback}: {other:?}"),
        };
        let info = f.git.commit_info(&tip).unwrap();
        assert_eq!(info.message, "real first\n", "emptied last commit must be dropped, fallback={fallback}");
        assert_eq!(info.author, author("First", "1700000100 +0000"), "fallback={fallback}");
        assert_eq!(info.parents, vec![onto.clone()], "fallback={fallback}");
        assert_eq!(info.tree, f.tree(&[("file", b"base\n"), ("t", b"topic\n"), ("u", b"shared\n")]), "fallback={fallback}");
        f.assert_state(&before);
        if TRACED { assert_emptied_route(&trace, fallback, true, extra); }
    }
}

/// The path taken, without requiring a commit-tree: a range whose every commit drops needs no new commit.
fn assert_route(trace: &PathBuf, fallback: bool) {
    let calls = fs::read_to_string(trace).unwrap();
    assert_eq!(calls.lines().any(|line| line == "replay"), !fallback, "{calls}");
    assert_eq!(calls.lines().any(|line| line == "merge-tree"), fallback, "{calls}");
}

/// SPEC-join's empty-commit rule requires fallback when native replay retains an emptied commit. In native mode,
/// merge-tree appears, and only after replay, exactly when `extra` (native kept one); fallback mode checks its path.
fn assert_emptied_route(trace: &PathBuf, fallback: bool, creates_commit: bool, extra: bool) {
    if fallback {
        if creates_commit { assert_path(trace, true, false); } else { assert_route(trace, true); }
        return;
    }
    let calls = fs::read_to_string(trace).unwrap();
    let replay = calls.lines().position(|line| line == "replay").expect("native replay must run");
    assert_eq!(calls.lines().any(|line| line == "merge-tree"), extra, "{calls}");
    assert!(calls.lines().take(replay).all(|line| line != "merge-tree"), "{calls}");
}

/// True when the commits real git's replay puts on `onto` outnumber the `kept` commits this fixture must keep.
fn native_kept_extra(f: &Fixture, base: &Oid, onto: &Oid, kept: usize) -> bool {
    let ReplayOutcome::Replayed(updates) = f.git.replay(onto, onto, base, "refs/heads/topic").unwrap() else {
        panic!("fixture's native replay must be clean");
    };
    let tip = updates.into_iter().find(|update| update.refname == "refs/heads/topic")
        .map(|update| update.new).unwrap_or_else(|| onto.clone());
    f.git.rev_list(onto, &tip).unwrap().len() > kept
}

struct Fixture { repo: TestRepo, git: Git }

impl Fixture {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        Self { repo, git }
    }
    fn run(&self, args: &[&str]) -> Vec<u8> { raw_git(&self.repo.path, args, &RawGitOpts::default()).stdout }
    /// The tree of exactly `files`, built in a scratch index so the repository's own index is untouched.
    fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let opts = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), self.repo.path.join(".git/oracle-index").into_os_string())], ..RawGitOpts::default() };
        raw_git(&self.repo.path, &["read-tree", "--empty"], &opts);
        for (path, bytes) in files {
            let out = raw_git(&self.repo.path, &["hash-object", "-w", "--stdin"], &RawGitOpts { stdin: Some(bytes.to_vec()), ..RawGitOpts::default() });
            let id = std::str::from_utf8(&out.stdout).unwrap().trim_end();
            raw_git(&self.repo.path, &["update-index", "--add", "--cacheinfo", "100644", id, path], &opts);
        }
        oid(&raw_git(&self.repo.path, &["write-tree"], &opts).stdout)
    }
    /// A commit of `tree` on `parents` by `author`, committed as `Mortar Test <test@example.invalid>` (TestRepo's identity) at a fixed date.
    fn commit(&self, tree: &Oid, parents: &[Oid], message: &str, author: &Person) -> Oid {
        let mut args = vec!["commit-tree", tree.as_str()];
        for parent in parents { args.extend(["-p", parent.as_str()]); }
        let env = [
            ("GIT_AUTHOR_NAME", author.name.as_str()), ("GIT_AUTHOR_EMAIL", author.email.as_str()),
            ("GIT_AUTHOR_DATE", author.date.as_deref().unwrap()),
            ("GIT_COMMITTER_NAME", "Mortar Test"), ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
            ("GIT_COMMITTER_DATE", "1700000999 +0000"),
        ];
        let opts = RawGitOpts {
            stdin: Some(message.as_bytes().to_vec()),
            env: env.iter().map(|(name, value)| (OsString::from(name), OsString::from(value))).collect(),
            ..RawGitOpts::default()
        };
        oid(&raw_git(&self.repo.path, &args, &opts).stdout)
    }
    fn anchor(&self, onto: &Oid, topic: &Oid) {
        self.run(&["update-ref", "refs/heads/main", onto.as_str()]);
        self.run(&["update-ref", "refs/heads/topic", topic.as_str()]);
        self.run(&["checkout", "--force", "main"]);
        fs::write(self.repo.path.join("local-only"), b"local work must survive\n").unwrap();
    }
    fn state(&self) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        (self.run(&["for-each-ref", "--format=%(refname) %(objectname)"]),
         fs::read(self.repo.path.join(".git/index")).unwrap(), self.run(&["rev-parse", "HEAD"]))
    }
    fn assert_state(&self, before: &(Vec<u8>, Vec<u8>, Vec<u8>)) {
        assert_eq!(&self.state(), before);
        assert_eq!(fs::read(self.repo.path.join("local-only")).unwrap(), b"local work must survive\n");
    }
    fn blob(&self, commit_or_tree: &Oid, path: &str) -> Vec<u8> { self.run(&["show", &format!("{commit_or_tree}:{path}")]) }
    fn names(&self, tree: &Oid) -> Vec<u8> { self.run(&["ls-tree", "-r", "--name-only", "-z", tree.as_str()]) }
    #[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: puts the shim first on the child's PATH
    fn runner(&self, fallback: bool) -> Option<(Runner, PathBuf)> {
        if !fallback && !self.git.replay_available().unwrap() {
            eprintln!("join native path unavailable; forced-fallback outcome remains exercised");
            return None;
        }
        eprintln!("join replay integration path: {}", if fallback { "forced fallback" } else { "native available" });
        let trace = self.repo.path.join(".git/replay-calls");
        // Only the capability probe is overridden; every merge, commit and native replay executes real git.
        let shim = self.repo.path.join(".git/replay-shim");
        fs::create_dir_all(&shim).unwrap();
        write_git_path_shim(&shim, common::REPLAY_FALLBACK_SHIM.as_bytes()).unwrap();
        Some((Runner { repo: self.repo.path.clone(), shim, trace: trace.clone(), fallback }, trace))
    }
    /// The native path only, untraced: the trace path is returned for the shape and nothing writes it.
    #[cfg(not(unix))] // Windows lacks an exec-bit #!/bin/sh git on PATH: forcing the fallback needs the shim
    fn runner(&self, fallback: bool) -> Option<(Runner, PathBuf)> {
        if fallback || !self.git.replay_available().unwrap() { return None; }
        Some((Runner { repo: self.repo.path.clone() }, self.repo.path.join(".git/replay-calls")))
    }
}

/// join::replay run in a child whose PATH starts with the folder (`shim`) of the git that traces, and can force,
/// the replay path.
#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: its child runs with the shim first on PATH
struct Runner { repo: PathBuf, shim: PathBuf, trace: PathBuf, fallback: bool }

/// join::replay run in this process, on whatever path join picks.
#[cfg(not(unix))] // Windows lacks an exec-bit #!/bin/sh git on PATH: no shim to start a child under
struct Runner { repo: PathBuf }

#[cfg(not(unix))] // Windows lacks an exec-bit #!/bin/sh git on PATH: no shim to start a child under
impl Runner {
    /// The replay result, or the Debug text of its error, as the child path returns them.
    fn replay(&self, base: &Oid, refname: &str, onto: &Oid) -> Result<ReplayResult, String> {
        replay(&Git::new(&self.repo), base, refname, onto).map_err(|error| format!("{error:?}"))
    }
}

#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: its child runs with the shim first on PATH
impl Runner {
    /// The child's replay result, or the Debug text of its error.
    fn replay(&self, base: &Oid, refname: &str, onto: &Oid) -> Result<ReplayResult, String> {
        let result = self.repo.join(".git/replay-result");
        let mut command = test_child("replay_worker").unwrap();
        command.env("PATH", path_with_first(&self.shim))
            .env("MORTAR_FORCE_FALLBACK", if self.fallback { "1" } else { "0" }).env("MORTAR_REPLAY_TRACE", &self.trace)
            .env("MORTAR_TEST_REPO", &self.repo).env("MORTAR_TEST_BASE", base.as_str()).env("MORTAR_TEST_REF", refname)
            .env("MORTAR_TEST_ONTO", onto.as_str()).env("MORTAR_TEST_RESULT", &result);
        assert_child_ok(&mut command);
        let text = fs::read_to_string(&result).unwrap();
        fs::remove_file(&result).unwrap();
        decode_replay(&text)
    }
}

#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: the child Runner starts with the shim first on PATH
#[test]
#[ignore = "join::replay in a child whose PATH starts with a git shim; started by Runner::replay"]
fn replay_worker() {
    let var = |name| std::env::var(name).unwrap();
    let id = |name| Oid::parse(&var(name)).unwrap();
    let result = replay(&Git::new(var("MORTAR_TEST_REPO")), &id("MORTAR_TEST_BASE"), &var("MORTAR_TEST_REF"), &id("MORTAR_TEST_ONTO"));
    fs::write(var("MORTAR_TEST_RESULT"), encode_replay(&result)).unwrap();
}

/// One line `clean <tip>`, `error <Debug>` or `conflicted <commit> <replayed_tip> <tree>`; a conflict adds a line
/// `remaining <id>...` and then one line per conflicted file.
#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: the shim-driven child's result encoding
fn encode_replay(result: &Result<ReplayResult, JoinError>) -> String {
    match result {
        Ok(ReplayResult::Clean(id)) => format!("clean {id}\n"),
        Err(error) => format!("error {error:?}"),
        Ok(ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files }) => {
            let mut text = format!("conflicted {commit} {replayed_tip} {tree}\nremaining");
            for id in remaining { text.push_str(&format!(" {id}")); }
            for file in files { text.push_str(&format!("\n{}", file.display())); }
            text + "\n"
        }
    }
}

#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: the shim-driven child's result decoding
fn decode_replay(text: &str) -> Result<ReplayResult, String> {
    if let Some(error) = text.strip_prefix("error ") { return Err(error.into()); }
    let mut lines = text.lines();
    let mut head = lines.next().unwrap().split(' ');
    let kind = head.next().unwrap();
    let mut ids = head.map(|id| Oid::parse(id).unwrap());
    if kind == "clean" { return Ok(ReplayResult::Clean(ids.next().unwrap())); }
    assert_eq!(kind, "conflicted", "{text}");
    let (commit, replayed_tip, tree) = (ids.next().unwrap(), ids.next().unwrap(), ids.next().unwrap());
    let remaining = lines.next().unwrap().split(' ').skip(1).map(|id| Oid::parse(id).unwrap()).collect();
    Ok(ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files: lines.map(PathBuf::from).collect() })
}

/// Runs a test child and fails with its output unless it exits successfully.
#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: runs only children that need the shim
fn assert_child_ok(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(output.status.success(), "child {:?} failed: {}\nstdout:\n{}\nstderr:\n{}", command, output.status,
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

fn oid(bytes: &[u8]) -> Oid { Oid::parse(std::str::from_utf8(bytes).unwrap().trim_end()).unwrap() }
fn author(name: &str, date: &str) -> Person { Person { name: name.into(), email: "author@example.invalid".into(), date: Some(date.into()) } }
fn assert_path(trace: &PathBuf, fallback: bool, conflict: bool) {
    let calls = fs::read_to_string(trace).unwrap();
    assert_eq!(calls.lines().any(|line| line == "replay"), !fallback, "{calls}");
    assert_eq!(calls.lines().any(|line| line == "merge-tree"), fallback || conflict, "{calls}");
    if fallback || conflict { assert!(calls.lines().any(|line| line == "commit-tree"), "{calls}"); }
}

// join::join cases, plus the public fallback refusal.
const JOIN_ZONE: &str = "it-zone";
const ZONE_REF: &str = "refs/heads/zone/it-zone";
const REQUEST_REF: &str = "refs/heads/request/task";
// The caller supplies attribution; lock and recovery cases are tested in cli.
const JOIN_ACTOR: &str = "join-it-3-caller";

#[test]
fn join_fast_forwards_only_the_zone_and_repeat_is_joined_without_another_op() {
    // Joins join -> protected oplog apply -> exact refs/log and inert repeat; the caller's lock is tested in cli.
    let f = Fixture::new();
    let initial = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&initial, &[], "base\n", &author("Base", "1700000000 +0000"));
    let changed = f.tree(&[("file", b"request\n")]);
    let tip = f.commit(&changed, std::slice::from_ref(&base), "request\n", &author("Topic", "1700000100 -0530"));
    join_refs(&f, &base, &tip);
    let before = f.state();
    assert_eq!(join::join(&f.git, &f.repo.path, JOIN_ZONE, REQUEST_REF, JOIN_ACTOR).unwrap(),
        join::JoinAnswer::FastForwarded { zone_ref: ZONE_REF.into(), from: base.clone(), to: tip.clone() });
    let expected = (moved_refs(&before.0, ZONE_REF, &base, &tip), before.1, before.2);
    f.assert_state(&expected);
    let common = f.git.common_dir().unwrap();
    let log = oplog::read_op_log(&common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].phase, oplog::OpPhase::Intent);
    assert_eq!(log.records[1].phase, oplog::OpPhase::Done);
    assert_eq!(log.records[1].kind, "join-fast-forward");
    assert_eq!(log.records[1].result, Some(oplog::OpResult::Moved));
    assert_eq!(log.records[1].moves, vec![oplog::RefMove { refname: ZONE_REF.into(), old: Some(base), new: tip.clone() }]);
    assert_eq!(log.records[1].actor, "join-it-3-caller");
    let bytes = fs::read(oplog::oplog_path(&common)).unwrap();
    assert_eq!(join::join(&f.git, &f.repo.path, JOIN_ZONE, REQUEST_REF, JOIN_ACTOR).unwrap(),
        join::JoinAnswer::Joined { zone_ref: ZONE_REF.into(), request_tip: tip });
    f.assert_state(&expected);
    assert_eq!(fs::read(oplog::oplog_path(&common)).unwrap(), bytes);
}

#[test]
fn join_rebases_a_moved_zone_and_stops_with_only_the_request_ref_moved() {
    // Joins merge-base -> real replay -> request CAS, deliberately not a zone fast-forward or worktree checkout.
    let f = Fixture::new();
    let base_tree = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let topic_tree = f.tree(&[("file", b"request\n")]);
    let message = "request change\n\nMortar-Request: task\nMortar-Zone: it-zone\n";
    let topic = f.commit(&topic_tree, std::slice::from_ref(&base), message, &author("Zoë", "1700000100 -0530"));
    let zone_tree = f.tree(&[("file", b"base\n"), ("upstream", b"zone change\n")]);
    let zone = f.commit(&zone_tree, &[base], "zone moved\n", &author("Zone", "1700000200 +0000"));
    join_refs(&f, &zone, &topic);
    let before = f.state();
    let new = match join::join(&f.git, &f.repo.path, JOIN_ZONE, REQUEST_REF, JOIN_ACTOR).unwrap() {
        join::JoinAnswer::Rebased { request_ref, from, to, folder_tree: None } => { assert_eq!(request_ref, REQUEST_REF); assert_eq!(from, topic); to }
        other => panic!("must stop after request rebase: {other:?}"),
    };
    assert_ne!(new, topic);
    let info = f.git.commit_info(&new).unwrap();
    assert_eq!(info.parents, vec![zone.clone()]);
    assert_eq!(info.tree, f.tree(&[("file", b"request\n"), ("upstream", b"zone change\n")]));
    assert_eq!(info.message, message);
    assert_eq!(info.author, author("Zoë", "1700000100 -0530"));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone));
    assert_eq!(f.state().0, moved_refs(&before.0, REQUEST_REF, &topic, &new));
    assert_eq!(fs::read(f.repo.path.join(".git/index")).unwrap(), before.1);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(new));
    assert_eq!(fs::read(f.repo.path.join("file")).unwrap(), b"request\n");
    assert!(!f.repo.path.join("upstream").exists(), "the caller, not join, checks out the replayed request");
    let log = oplog::read_op_log(&f.git.common_dir().unwrap()).unwrap();
    assert_eq!(log.records.len(), 2);
    assert!(log.records.iter().all(|record| record.kind == "join-rebase"));
    assert_eq!(log.records[1].phase, oplog::OpPhase::Done);
    assert_eq!(log.records[1].moves[0].refname, REQUEST_REF);
    assert_eq!(log.records[1].actor, "join-it-3-caller");
}

#[test]
fn join_conflict_lists_files_writes_exact_resolve_state_and_moves_no_ref() {
    // Joins replay conflict -> mortar-join.json serialization/filesystem -> exact paused state and unchanged refs.
    let f = Fixture::new();
    let base_tree = f.tree(&[("conflict file.txt", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let bad_tree = f.tree(&[("conflict file.txt", b"request\n")]);
    let bad = f.commit(&bad_tree, std::slice::from_ref(&base), "conflicting change\n", &author("Topic", "1700000100 +0000"));
    let later_tree = f.tree(&[("conflict file.txt", b"request\n"), ("later", b"not replayed yet\n")]);
    let tip = f.commit(&later_tree, std::slice::from_ref(&bad), "remaining\n", &author("Later", "1700000200 +0000"));
    let zone_tree = f.tree(&[("conflict file.txt", b"zone\n")]);
    let zone = f.commit(&zone_tree, std::slice::from_ref(&base), "zone moved\n", &author("Zone", "1700000300 +0000"));
    join_refs(&f, &zone, &tip);
    let conflict_tree = match f.git.merge_tree(&zone, Some(&base), &zone, &bad).unwrap() {
        gitio::MergeTreeOutcome::Conflicted { tree, files } => { assert_eq!(files, vec![PathBuf::from("conflict file.txt")]); tree }
        other => panic!("fixture must be a real shared-line conflict: {other:?}"),
    };
    let before = f.state();
    let common = f.git.common_dir().unwrap();
    let state = match join::join(&f.git, &f.repo.path, JOIN_ZONE, REQUEST_REF, JOIN_ACTOR).unwrap() {
        join::JoinAnswer::Conflicted { commit, files, state } => {
            assert_eq!(commit, bad); assert_eq!(files, vec![PathBuf::from("conflict file.txt")]); state
        }
        other => panic!("expected paused join: {other:?}"),
    };
    assert_eq!(state, common.join("mortar-join.json"));
    let expected = format!("{{\"request_ref\":\"{REQUEST_REF}\",\"request_tip\":\"{tip}\",\"onto\":\"{zone}\",\"replayed_tip\":\"{zone}\",\"commit\":\"{bad}\",\"tree\":\"{conflict_tree}\",\"remaining\":[\"{tip}\"],\"files\":[\"conflict file.txt\"],\"all_files\":[\"conflict file.txt\"],\"files_written\":false,\"rebased_to\":null,\"folder_tree\":null}}\n");
    assert_eq!(fs::read_to_string(state).unwrap(), expected);
    let conflicted = String::from_utf8(f.blob(&conflict_tree, "conflict file.txt")).unwrap();
    assert!(conflicted.contains("<<<<<<<") && conflicted.contains("zone\n") && conflicted.contains("request\n"), "{conflicted}");
    f.assert_state(&before);
    assert!(oplog::read_op_log(&common).unwrap().records.is_empty());
}

#[test]
fn join_missing_zone_or_request_is_named_without_history() {
    // Joins actual missing-ref observation -> named typed refusal without ref/index/file/history mutation.
    for missing_zone in [true, false] {
        let f = Fixture::new();
        let contents = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&contents, &[], "base\n", &author("Base", "1700000000 +0000"));
        let topic = f.commit(&contents, std::slice::from_ref(&base), "request\n", &author("Topic", "1700000100 +0000"));
        join_refs(&f, &base, &topic);
        f.run(&["checkout", "--force", "main"]);
        f.run(&["update-ref", "-d", if missing_zone { ZONE_REF } else { REQUEST_REF }]);
        let before = f.state();
        match (missing_zone, join::join(&f.git, &f.repo.path, JOIN_ZONE, REQUEST_REF, JOIN_ACTOR).unwrap_err()) {
            (true, join::JoinRunError::ZoneMissing(name)) => assert_eq!(name, ZONE_REF),
            (false, join::JoinRunError::RequestMissing(name)) => assert_eq!(name, REQUEST_REF),
            (_, other) => panic!("wrong missing-ref refusal: {other:?}"),
        }
        f.assert_state(&before);
        let common = f.git.common_dir().unwrap();
        assert!(oplog::read_op_log(&common).unwrap().records.is_empty());
    }
}

// Caller-held lock and kill-mid-join/recover integration is tested in cli. No join-owned-lock crash fixture is
// kept here.

#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: the shim forces the fallback and traces its calls
#[test]
fn fallback_refuses_empty_author_date_naming_the_original_commit_before_merge_or_commit_tree() {
    // An actual malformed commit remains readable by gitio, but public join::replay must not silently re-date it.
    let f = Fixture::new();
    let contents = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&contents, &[], "base\n", &author("Base", "1700000000 +0000"));
    let raw = format!("tree {contents}\nparent {base}\nauthor No Date <no-date@example.invalid> \ncommitter Committer <committer@example.invalid> 1700000200 +0000\n\nrequest with empty date\n");
    let out = raw_git(&f.repo.path, &["hash-object", "--literally", "-t", "commit", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(raw.as_bytes().to_vec()), ..RawGitOpts::default()
    });
    let malformed = oid(&out.stdout);
    assert_eq!(f.git.commit_info(&malformed).unwrap().author.date.as_deref(), Some(""));
    f.anchor(&base, &malformed);
    let before = f.state();
    let commits = f.run(&["cat-file", "--batch-all-objects", "--batch-check=%(objecttype) %(objectname)"]);
    let (runner, trace) = f.runner(true).unwrap();
    assert_eq!(runner.replay(&base, "refs/heads/topic", &base).unwrap_err(), format!("{:?}", JoinError::EmptyAuthorDate(malformed)));
    assert!(fs::read_to_string(trace).unwrap_or_default().is_empty(), "refusal must precede merge-tree and commit-tree");
    assert_eq!(f.run(&["cat-file", "--batch-all-objects", "--batch-check=%(objecttype) %(objectname)"]), commits);
    f.assert_state(&before);
}

fn join_refs(f: &Fixture, zone: &Oid, topic: &Oid) {
    f.run(&["update-ref", ZONE_REF, zone.as_str()]);
    f.run(&["update-ref", REQUEST_REF, topic.as_str()]);
    f.anchor(topic, topic);
    f.run(&["checkout", "--force", "request/task"]);
}

fn moved_refs(before: &[u8], name: &str, old: &Oid, new: &Oid) -> Vec<u8> {
    let old_line = format!("{name} {old}\n");
    let before = std::str::from_utf8(before).unwrap();
    assert!(before.contains(&old_line));
    before.replace(&old_line, &format!("{name} {new}\n")).into_bytes()
}
