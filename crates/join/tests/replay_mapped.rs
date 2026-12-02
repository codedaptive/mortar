//! Public join::replay_mapped with real git. Each source commit maps to the running tip after it. Its own Fixture,
//! as join_rit keeps its own.
//! On Unix every test runs under both runner setups (native replay available, where git has it, and forced unavailable): each call
//! runs in a child of this test binary whose PATH puts a git shim first, which forces the fallback when asked and
//! traces the git calls, so the tests also check that replay_mapped never reaches git's replay (see child).
//! On other platforms the calls run in-process, only where native replay is available, and the tests check the
//! outcome and the mapping against the repository's real commits; the forced fallback pass and the trace need the
//! shim, so they are Unix only (see in_process).
use gitio::{Git, Oid, Person};
use join::ReplayResult;
use std::{ffi::OsString, fs, path::PathBuf};
use testkit::{raw_git, RawGitOpts, TestRepo};

mod common;

const TOPIC: &str = "refs/heads/topic";

#[test]
fn clean_range_of_two_maps_each_commit_to_its_replayed_commit_and_the_last_to_the_tip() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let first_message = "first change\n\nWuji-Change-Id: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nWuji-Zone: topic\n";
        let first = f.commit(&f.tree(&[("file", b"topic\n")]), std::slice::from_ref(&base), first_message, &author("Zoë Ångström", "1700000100 -0530"));
        let second_tree = f.tree(&[("file", b"topic\n"), ("second", b"second payload\n")]);
        let second = f.commit(&second_tree, std::slice::from_ref(&first), "second change\n", &author("Second", "1700000200 +0930"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("upstream", b"upstream payload\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000300 +0000"));
        f.anchor(&onto, &second);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        runner.assert_commit_by_commit(&out, &onto, true);
        let tip = clean(&out.result, fallback);
        let mapped = out.mapped;
        assert_eq!(mapped.len(), 2, "fallback={fallback}");
        assert_eq!((mapped[0].0.clone(), mapped[1].0.clone()), (first.clone(), second.clone()), "oldest first");
        assert_eq!(mapped[1].1, tip, "the last entry is the Clean tip, fallback={fallback}");
        let one = f.git.commit_info(&mapped[0].1).unwrap();
        assert_eq!(one.parents, vec![onto.clone()]);
        assert_eq!(one.message, first_message);
        assert_eq!(one.author, author("Zoë Ångström", "1700000100 -0530"));
        assert_eq!(one.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"upstream payload\n")]));
        let two = f.git.commit_info(&tip).unwrap();
        assert_eq!(two.parents, vec![mapped[0].1.clone()]);
        assert_eq!(two.message, "second change\n");
        assert_eq!(two.author, author("Second", "1700000200 +0930"));
        assert_eq!(two.tree, f.tree(&[("file", b"topic\n"), ("second", b"second payload\n"), ("upstream", b"upstream payload\n")]));
        assert_ne!(mapped[0].1, first);
        f.assert_state(&before);
    }
}

#[test]
fn emptied_first_commit_maps_to_onto_and_the_next_commit_sits_on_onto() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let emptied = f.commit(&onto_tree, std::slice::from_ref(&base), "emptied first\n", &author("First", "1700000100 +0000"));
        let real_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")]);
        let real = f.commit(&real_tree, std::slice::from_ref(&emptied), "real second\n", &author("Second", "1700000200 +0000"));
        f.anchor(&onto, &real);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        let tip = clean(&out.result, fallback);
        assert_eq!(out.mapped, vec![(emptied, onto.clone()), (real, tip.clone())], "fallback={fallback}");
        let info = f.git.commit_info(&tip).unwrap();
        assert_eq!(info.parents, vec![onto.clone()]);
        assert_eq!(info.message, "real second\n");
        assert_eq!(info.author, author("Second", "1700000200 +0000"));
        assert_eq!(info.tree, f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")]));
        f.assert_state(&before);
        runner.assert_commit_by_commit(&out, &onto, true);
    }
}

#[test]
fn emptied_middle_commit_maps_to_the_previous_replayed_commit() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto = f.commit(&f.tree(&[("file", b"base\n"), ("u", b"shared\n")]), std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let one = f.commit(&f.tree(&[("file", b"base\n"), ("t", b"one\n")]), std::slice::from_ref(&base), "real first\n", &author("First", "1700000100 +0000"));
        let two = f.commit(&f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")]), std::slice::from_ref(&one), "emptied middle\n", &author("Second", "1700000200 +0000"));
        let three_tree = f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n"), ("v", b"three\n")]);
        let three = f.commit(&three_tree, std::slice::from_ref(&two), "real third\n", &author("Third", "1700000300 +0000"));
        f.anchor(&onto, &three);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        runner.assert_commit_by_commit(&out, &onto, true);
        let tip = clean(&out.result, fallback);
        let mapped = out.mapped;
        assert_eq!(mapped.len(), 3, "fallback={fallback}");
        let first_replayed = mapped[0].1.clone();
        assert_eq!(mapped, vec![(one, first_replayed.clone()), (two, first_replayed.clone()), (three, tip.clone())], "fallback={fallback}");
        let first_info = f.git.commit_info(&first_replayed).unwrap();
        assert_eq!(first_info.parents, vec![onto.clone()]);
        assert_eq!(first_info.message, "real first\n");
        assert_eq!(first_info.tree, f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")]));
        let tip_info = f.git.commit_info(&tip).unwrap();
        assert_eq!(tip_info.parents, vec![first_replayed]);
        assert_eq!(tip_info.message, "real third\n");
        assert_eq!(tip_info.author, author("Third", "1700000300 +0000"));
        assert_eq!(tip_info.tree, f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n"), ("v", b"three\n")]));
        f.assert_state(&before);
    }
}

#[test]
fn emptied_last_commit_maps_to_the_previous_replayed_commit_which_is_the_tip() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto = f.commit(&f.tree(&[("file", b"base\n"), ("u", b"shared\n")]), std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let one = f.commit(&f.tree(&[("file", b"base\n"), ("t", b"one\n")]), std::slice::from_ref(&base), "real first\n", &author("First", "1700000100 +0000"));
        let two = f.commit(&f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")]), std::slice::from_ref(&one), "emptied last\n", &author("Second", "1700000200 +0000"));
        f.anchor(&onto, &two);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        let tip = clean(&out.result, fallback);
        assert_eq!(out.mapped, vec![(one, tip.clone()), (two, tip.clone())], "fallback={fallback}");
        let info = f.git.commit_info(&tip).unwrap();
        assert_eq!(info.parents, vec![onto.clone()]);
        assert_eq!(info.message, "real first\n");
        assert_eq!(info.author, author("First", "1700000100 +0000"));
        assert_eq!(info.tree, f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")]));
        f.assert_state(&before);
        runner.assert_commit_by_commit(&out, &onto, true);
    }
}

#[test]
fn every_commit_dropped_is_clean_onto_and_every_entry_maps_to_onto() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("v", b"also shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let one = f.commit(&f.tree(&[("file", b"base\n"), ("u", b"shared\n")]), std::slice::from_ref(&base), "emptied one\n", &author("First", "1700000100 +0000"));
        let two = f.commit(&onto_tree, std::slice::from_ref(&one), "emptied two\n", &author("Second", "1700000200 +0000"));
        f.anchor(&onto, &two);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        assert_eq!(out.result, ReplayResult::Clean(onto.clone()), "fallback={fallback}");
        assert_eq!(out.mapped, vec![(one, onto.clone()), (two, onto.clone())], "fallback={fallback}");
        f.assert_state(&before);
        runner.assert_commit_by_commit(&out, &onto, true);
    }
}

#[test]
fn already_empty_source_commit_is_kept_as_a_new_commit_with_its_parents_tree() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto = f.commit(&f.tree(&[("file", b"base\n"), ("upstream", b"up\n")]), std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let topic_tree = f.tree(&[("file", b"topic\n")]);
        let one = f.commit(&topic_tree, std::slice::from_ref(&base), "real first\n", &author("First", "1700000100 +0000"));
        let two = f.commit(&topic_tree, std::slice::from_ref(&one), "empty at source\n", &author("Second", "1700000200 +0000"));
        f.anchor(&onto, &two);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        runner.assert_commit_by_commit(&out, &onto, true);
        let tip = clean(&out.result, fallback);
        let mapped = out.mapped;
        assert_eq!(mapped.len(), 2, "fallback={fallback}");
        assert_eq!((mapped[0].0.clone(), mapped[1].0.clone()), (one, two));
        assert_eq!(mapped[1].1, tip);
        assert_ne!(mapped[1].1, mapped[0].1, "the empty source commit is kept, fallback={fallback}");
        let first = f.git.commit_info(&mapped[0].1).unwrap();
        assert_eq!(first.parents, vec![onto.clone()]);
        assert_eq!(first.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"up\n")]));
        let kept = f.git.commit_info(&tip).unwrap();
        assert_eq!(kept.parents, vec![mapped[0].1.clone()]);
        assert_eq!(kept.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"up\n")]));
        assert_eq!(kept.message, "empty at source\n");
        assert_eq!(kept.author, author("Second", "1700000200 +0000"));
        f.assert_state(&before);
    }
}

#[test]
fn empty_range_is_clean_onto_with_no_entries() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto = f.commit(&f.tree(&[("file", b"onto\n")]), std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        f.anchor(&onto, &base);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        assert_eq!(out.result, ReplayResult::Clean(onto.clone()), "fallback={fallback}");
        assert!(out.mapped.is_empty(), "fallback={fallback}");
        f.assert_state(&before);
        runner.assert_commit_by_commit(&out, &onto, false);
    }
}

#[test]
fn conflict_at_the_second_of_three_maps_only_the_first_and_matches_replays_conflict() {
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("log.txt", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let first_tree = f.tree(&[("log.txt", b"base\n"), ("clean", b"first replayed\n")]);
        let first = f.commit(&first_tree, std::slice::from_ref(&base), "clean first\n", &author("First", "1700000100 +0000"));
        let bad_tree = f.tree(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n")]);
        let bad = f.commit(&bad_tree, std::slice::from_ref(&first), "conflict second\n", &author("Second", "1700000200 +0000"));
        let last_tree = f.tree(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n"), ("later", b"must wait\n")]);
        let last = f.commit(&last_tree, std::slice::from_ref(&bad), "remaining third\n", &author("Third", "1700000300 +0000"));
        let onto = f.commit(&f.tree(&[("log.txt", b"onto\n")]), std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        f.anchor(&onto, &last);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        runner.assert_commit_by_commit(&out, &onto, true);
        let replayed_tip = match out.result.clone() {
            ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
                assert_eq!(commit, bad.clone());
                assert_eq!(remaining, vec![last.clone()]);
                assert_eq!(files, vec![PathBuf::from("log.txt")]);
                let content = String::from_utf8(f.blob(&tree, "log.txt")).unwrap();
                assert!(content.contains("<<<<<<<") && content.contains("onto\n") && content.contains("topic\n"), "{content}");
                assert_eq!(f.blob(&tree, "clean"), b"first replayed\n");
                replayed_tip
            }
            other => panic!("expected named conflict, fallback={fallback}: {other:?}"),
        };
        assert_eq!(out.mapped, vec![(first, replayed_tip.clone())], "fallback={fallback}");
        let replayed = f.git.commit_info(&replayed_tip).unwrap();
        assert_eq!(replayed.parents, vec![onto.clone()]);
        assert_eq!(replayed.message, "clean first\n");
        assert_eq!(replayed.tree, f.tree(&[("log.txt", b"onto\n"), ("clean", b"first replayed\n")]));
        match runner.replay(&base, &onto) {
            ReplayResult::Conflicted { commit, replayed_tip: other_tip, remaining, files, .. } => {
                assert_eq!((commit, remaining, files), (bad, vec![last], vec![PathBuf::from("log.txt")]));
                assert_eq!(shape(&f, &other_tip, &onto), shape(&f, &replayed_tip, &onto), "fallback={fallback}");
            }
            other => panic!("replay must name the same conflict, fallback={fallback}: {other:?}"),
        }
        f.assert_state(&before);
    }
}

#[test]
fn replay_and_replay_mapped_give_the_same_chain_of_trees_messages_and_authors() {
    // Emptied, real, empty-at-source, real: replay's chosen path and replay_mapped must agree on every tree, message and author.
    for fallback in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("file", b"base\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000500 +0000"));
        let one = f.commit(&onto_tree, std::slice::from_ref(&base), "emptied one\n", &author("First", "1700000100 +0000"));
        let two_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n")]);
        let two = f.commit(&two_tree, std::slice::from_ref(&one), "real two\n", &author("Second", "1700000200 -0530"));
        let three = f.commit(&two_tree, std::slice::from_ref(&two), "empty three\n", &author("Third", "1700000300 +0000"));
        let four_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n"), ("w", b"four\n")]);
        let four = f.commit(&four_tree, std::slice::from_ref(&three), "real four\n\nWuji-Request: request-1\n", &author("Fourth", "1700000400 +0930"));
        f.anchor(&onto, &four);
        let before = f.state();
        let Some(runner) = f.runner(fallback) else { continue };
        let out = runner.replay_mapped(&base, &onto);
        runner.assert_commit_by_commit(&out, &onto, true);
        let mapped_tip = clean(&out.result, fallback);
        let replay_tip = match runner.replay(&base, &onto) {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, fallback={fallback}: {other:?}"),
        };
        let expected = vec![
            (f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n")]), "real two\n".to_string(), author("Second", "1700000200 -0530")),
            (f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n")]), "empty three\n".to_string(), author("Third", "1700000300 +0000")),
            (f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n"), ("w", b"four\n")]), "real four\n\nWuji-Request: request-1\n".to_string(), author("Fourth", "1700000400 +0930")),
        ];
        assert_eq!(shape(&f, &mapped_tip, &onto), expected, "replay_mapped, fallback={fallback}");
        assert_eq!(shape(&f, &replay_tip, &onto), expected, "replay, fallback={fallback}");
        let mapped = out.mapped;
        let sources: Vec<Oid> = mapped.iter().map(|(source, _)| source.clone()).collect();
        assert_eq!(sources, vec![one, two, three, four]);
        assert_eq!(mapped[0].1, onto);
        assert_eq!(mapped[3].1, mapped_tip);
        f.assert_state(&before);
    }
}

struct Fixture { repo: TestRepo, git: Git }

impl Fixture {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        Self { repo, git }
    }
    fn run(&self, args: &[&str]) -> Vec<u8> { raw_git(&self.repo.path, args, &RawGitOpts::default()).stdout }
    /// The tree holding exactly `files`, built in a scratch index so the folder's own index stays as it is.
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
    /// A commit by `person` with a fixed committer and date, so the same inputs give the same id.
    fn commit(&self, tree: &Oid, parents: &[Oid], message: &str, person: &Person) -> Oid {
        let mut args = vec!["commit-tree", tree.as_str()];
        for parent in parents { args.extend(["-p", parent.as_str()]); }
        let date = person.date.as_deref().unwrap_or_else(|| panic!("fixture author {} has no date", person.name));
        let env = [("GIT_AUTHOR_NAME", person.name.as_str()), ("GIT_AUTHOR_EMAIL", person.email.as_str()), ("GIT_AUTHOR_DATE", date),
            ("GIT_COMMITTER_NAME", "Replay Committer"), ("GIT_COMMITTER_EMAIL", "committer@example.invalid"),
            ("GIT_COMMITTER_DATE", "1700000999 +0000")].map(|(name, value)| (OsString::from(name), OsString::from(value))).to_vec();
        oid(&raw_git(&self.repo.path, &args, &RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, cwd: None }).stdout)
    }
    fn anchor(&self, onto: &Oid, topic: &Oid) {
        self.run(&["update-ref", "refs/heads/main", onto.as_str()]);
        self.run(&["update-ref", TOPIC, topic.as_str()]);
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
}

/// What a call gave: the result, and the (source, replayed) pairs replay_mapped mapped (none for replay).
struct Outcome { result: ReplayResult, mapped: Vec<(Oid, Oid)> }

fn oid(bytes: &[u8]) -> Oid { Oid::parse(std::str::from_utf8(bytes).unwrap().trim_end()).unwrap() }
fn author(name: &str, date: &str) -> Person { Person { name: name.into(), email: "author@example.invalid".into(), date: Some(date.into()) } }
fn clean(result: &ReplayResult, fallback: bool) -> Oid {
    match result {
        ReplayResult::Clean(id) => id.clone(),
        other => panic!("expected clean replay_mapped, fallback={fallback}: {other:?}"),
    }
}

/// The chain from `tip` back to `stop`, oldest first, as (tree, message, author): oids aside, what a replay gave.
fn shape(f: &Fixture, tip: &Oid, stop: &Oid) -> Vec<(Oid, String, Person)> {
    let mut chain = Vec::new();
    let mut at = tip.clone();
    while &at != stop {
        let info = f.git.commit_info(&at).unwrap();
        assert_eq!(info.parents.len(), 1, "a replayed chain is linear");
        chain.push((info.tree, info.message, info.author));
        at = info.parents[0].clone();
    }
    chain.reverse();
    chain
}

/// Checks `out.mapped` against the repository's real commits, oldest first from `onto`: a source that maps to the
/// running tip was emptied; any other maps to a new commit on exactly the running tip with the source's message and
/// author, which becomes the running tip. The result's tip (Clean, or Conflicted's replayed_tip) is the last running tip.
fn assert_mapped_one_by_one(git: &Git, out: &Outcome, onto: &Oid) {
    let mut running = onto.clone();
    for (source, replayed) in &out.mapped {
        if replayed == &running { continue }
        let (made, from) = (git.commit_info(replayed).unwrap(), git.commit_info(source).unwrap());
        assert_eq!(made.parents, vec![running.clone()], "source {source} replayed as {replayed}: parents");
        assert_eq!((made.message, made.author), (from.message, from.author), "source {source} replayed as {replayed}: message and author");
        running = replayed.clone();
    }
    let tip = match &out.result {
        ReplayResult::Clean(tip) => tip,
        ReplayResult::Conflicted { replayed_tip, .. } => replayed_tip,
    };
    assert_eq!(tip, &running, "the result's tip is the last mapped commit");
}

/// Each call runs in a child of this test binary whose PATH puts the git shim first.
#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: the shim that forces the fallback and traces the calls
mod child {
    use super::{common::REPLAY_FALLBACK_SHIM, Fixture, Outcome, TOPIC};
    use gitio::{Git, Oid};
    use join::{replay, replay_mapped, ReplayResult};
    use std::{fs, path::{Path, PathBuf}};
    use testkit::{path_with_first, test_child, write_git_path_shim};

    impl Fixture {
        /// The setup for one pass, or None when this git has no native replay to leave available.
        pub(super) fn runner(&self, fallback: bool) -> Option<Runner> {
            if !fallback && !self.git.replay_available().unwrap() {
                eprintln!("join native path unavailable; forced-fallback outcome remains exercised");
                return None;
            }
            eprintln!("join replay_mapped runner: {}", if fallback { "native replay forced unavailable" } else { "native available" });
            let git_dir = self.repo.path.join(".git");
            // Only the capability probe is overridden; every merge, commit and native replay executes real git.
            let shim = git_dir.join("replay-shim");
            fs::create_dir_all(&shim).unwrap();
            write_git_path_shim(&shim, REPLAY_FALLBACK_SHIM.as_bytes()).unwrap();
            Some(Runner { repo: self.repo.path.clone(), shim, trace: git_dir.join("replay-calls"), fallback })
        }
    }

    /// Runs replay_mapped or replay in a child whose PATH starts with the shim, which forces the fallback when asked
    /// and appends each replay (other than the `-h` probe), merge-tree and commit-tree it runs to `trace`.
    pub(super) struct Runner { repo: PathBuf, shim: PathBuf, trace: PathBuf, fallback: bool }

    impl Runner {
        pub(super) fn replay_mapped(&self, base: &Oid, onto: &Oid) -> Outcome { self.call("child::replay_mapped_worker", base, onto) }
        pub(super) fn replay(&self, base: &Oid, onto: &Oid) -> ReplayResult { self.call("child::replay_worker", base, onto).result }
        /// The mapping matches the real commits, and the trace shows replay_mapped never runs git's replay under
        /// either setup and runs merge-tree exactly when `merged` (a non-empty range).
        pub(super) fn assert_commit_by_commit(&self, out: &Outcome, onto: &Oid, merged: bool) {
            super::assert_mapped_one_by_one(&Git::new(&self.repo), out, onto);
            let calls = fs::read_to_string(&self.trace).unwrap_or_default();
            assert!(!calls.lines().any(|line| line == "replay"), "{calls}");
            assert_eq!(calls.lines().any(|line| line == "merge-tree"), merged, "{calls}");
        }
        fn call(&self, worker: &str, base: &Oid, onto: &Oid) -> Outcome {
            let out = self.repo.join(".git/replay-outcome");
            let output = test_child(worker).unwrap()
                .env("PATH", path_with_first(&self.shim))
                .env("WUJI_FORCE_FALLBACK", if self.fallback { "1" } else { "0" })
                .env("WUJI_REPLAY_TRACE", &self.trace)
                .env("WUJI_TEST_REPO", &self.repo).env("WUJI_TEST_BASE", base.as_str())
                .env("WUJI_TEST_ONTO", onto.as_str()).env("WUJI_TEST_OUT", &out)
                .output().unwrap();
            assert!(output.status.success(), "{worker}, fallback={}: {}\nstdout:\n{}\nstderr:\n{}", self.fallback, output.status,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            let text = fs::read_to_string(&out).unwrap();
            fs::remove_file(&out).unwrap();
            read_outcome(&text)
        }
    }

    #[test]
    #[ignore = "child of the replay_mapped tests: runs with their git shim first on PATH"]
    fn replay_mapped_worker() {
        let (git, base, onto, out) = worker_inputs();
        let replayed = replay_mapped(&git, &base, TOPIC, &onto).unwrap();
        let mapped: String = replayed.mapped.iter().map(|entry| format!("mapped {} {}\n", entry.source, entry.replayed)).collect();
        fs::write(out, result_lines(&replayed.result) + &mapped).unwrap();
    }

    #[test]
    #[ignore = "child of the replay_mapped tests: runs with their git shim first on PATH"]
    fn replay_worker() {
        let (git, base, onto, out) = worker_inputs();
        fs::write(out, result_lines(&replay(&git, &base, TOPIC, &onto).unwrap())).unwrap();
    }

    /// The worker's Git, base, onto and outcome file, from the variables Runner::call sets.
    fn worker_inputs() -> (Git, Oid, Oid, PathBuf) {
        let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
        (Git::new(Path::new(&var("WUJI_TEST_REPO"))), Oid::parse(&var("WUJI_TEST_BASE")).unwrap(),
         Oid::parse(&var("WUJI_TEST_ONTO")).unwrap(), PathBuf::from(var("WUJI_TEST_OUT")))
    }

    /// One tagged line per field: `clean <tip>`, or `conflicted <commit> <replayed_tip> <tree>` then a `remaining <id>`
    /// line per remaining commit and a `file <path>` line per conflicted path.
    fn result_lines(result: &ReplayResult) -> String {
        match result {
            ReplayResult::Clean(tip) => format!("clean {tip}\n"),
            ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
                let mut text = format!("conflicted {commit} {replayed_tip} {tree}\n");
                text.extend(remaining.iter().map(|id| format!("remaining {id}\n")));
                text.extend(files.iter().map(|path| format!("file {}\n", path.display())));
                text
            }
        }
    }

    /// Reads back what the worker wrote with result_lines and its `mapped <source> <replayed>` lines.
    fn read_outcome(text: &str) -> Outcome {
        let (mut head, mut remaining, mut files, mut mapped) = (None, Vec::new(), Vec::new(), Vec::new());
        for line in text.lines() {
            let (tag, rest) = line.split_once(' ').unwrap();
            let ids = || rest.split(' ').map(|id| Oid::parse(id).unwrap()).collect::<Vec<_>>();
            match tag {
                "clean" | "conflicted" => head = Some((tag, ids())),
                "remaining" => remaining.extend(ids()),
                "file" => files.push(PathBuf::from(rest)),
                "mapped" => { let pair = ids(); mapped.push((pair[0].clone(), pair[1].clone())); }
                other => panic!("unknown outcome line {other}: {text}"),
            }
        }
        let result = match head.unwrap_or_else(|| panic!("no result line: {text}")) {
            ("clean", ids) => ReplayResult::Clean(ids[0].clone()),
            (_, ids) => ReplayResult::Conflicted { commit: ids[0].clone(), replayed_tip: ids[1].clone(), remaining, tree: ids[2].clone(), files },
        };
        Outcome { result, mapped }
    }
}

/// Each call runs in this process, on real git, with native replay available; without the shim there is no forced
/// fallback and no trace, so the outcome and the mapping against the real commits are checked.
#[cfg(not(unix))] // Windows lacks an exec-bit #!/bin/sh git on PATH: so calls run here, without forced fallback or trace
mod in_process {
    use super::{Fixture, Outcome, TOPIC};
    use gitio::{Git, Oid};
    use join::{replay, replay_mapped, ReplayResult};
    use std::path::PathBuf;

    impl Fixture {
        /// The setup for one pass: None when `fallback` (forcing it needs the shim) or when this git has no native replay.
        pub(super) fn runner(&self, fallback: bool) -> Option<Runner> {
            if fallback || !self.git.replay_available().unwrap() {
                eprintln!("join replay_mapped runner skipped: fallback={fallback}; forcing the fallback needs the git shim");
                return None;
            }
            Some(Runner { repo: self.repo.path.clone() })
        }
    }

    /// Runs replay_mapped or replay in this process on the fixture's repository.
    pub(super) struct Runner { repo: PathBuf }

    impl Runner {
        pub(super) fn replay_mapped(&self, base: &Oid, onto: &Oid) -> Outcome {
            let replayed = replay_mapped(&Git::new(&self.repo), base, TOPIC, onto).unwrap();
            Outcome { result: replayed.result, mapped: replayed.mapped.into_iter().map(|entry| (entry.source, entry.replayed)).collect() }
        }
        pub(super) fn replay(&self, base: &Oid, onto: &Oid) -> ReplayResult { replay(&Git::new(&self.repo), base, TOPIC, onto).unwrap() }
        /// The mapping is checked against the real commits. That replay_mapped never runs git's replay and that a
        /// non-empty range runs merge-tree is visible only in the shim's trace, so `_merged` is checked on Unix only.
        pub(super) fn assert_commit_by_commit(&self, out: &Outcome, onto: &Oid, _merged: bool) {
            super::assert_mapped_one_by_one(&Git::new(&self.repo), out, onto);
        }
    }
}
