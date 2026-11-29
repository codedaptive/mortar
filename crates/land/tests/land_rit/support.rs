use gitio::{Git, Oid, RunOpts};
use std::path::{Path, PathBuf};
use std::process::Command;
use testkit::TestRepo;

pub const CHANGE_ID: &str = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
pub struct Fixture { pub git: Git, pub common: PathBuf, pub source: Oid, _repo: TestRepo }
impl Fixture {
    /// The repository's own config names who commits (when the environment names no identity) and turns commit
    /// signing off, so a signing setting in the user's global config cannot change what a commit is.
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap(); let git = Git::new(&repo.path);
        for (key, value) in [("user.name", "Land RIT"), ("user.email", "land@example.invalid"), ("commit.gpgsign", "false")] {
            config(&repo.path, key, value);
        }
        let base_tree = tree(&git, b"base\n");
        let base = git.commit_tree(&base_tree, &[], "base\n", None, None).unwrap();
        let source_tree = tree(&git, b"zone change\n");
        let source = git.commit_tree(&source_tree, std::slice::from_ref(&base),
            &format!("request change\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Request: task\nMortar-Zone: core\n"), None, None).unwrap();
        // A literal known prior ID makes the trailer expectation independent of random new-ID generation.
        let prior = git.commit_tree(&base_tree, std::slice::from_ref(&base),
            &format!("prior squash\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Zone: core\nMortar-Squash-Of: {base}\n"), None, None).unwrap();
        for (name, tip) in [("refs/heads/main", &base), ("refs/heads/integration", &base),
            ("refs/heads/zone/core", &source), ("refs/mortar/squash/core", &prior)] {
            git.run(&["update-ref", name, tip.as_str()], &RunOpts::default()).unwrap();
        }
        let common = git.common_dir().unwrap(); Self { git, common, source, _repo: repo }
    }
}
/// Sets one config key with git itself rather than gitio, so the fixture does not depend on the code under test.
/// The repository variables a git hook exports are removed, so the command targets this repository from inside one.
fn config(repo: &Path, key: &str, value: &str) {
    let status = Command::new("git").arg("-C").arg(repo).args(["config", key, value])
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_PREFIX").env_remove("GIT_OBJECT_DIRECTORY").status().unwrap();
    assert!(status.success(), "git config {key} {value}: {status}");
}
fn tree(git: &Git, bytes: &[u8]) -> Oid {
    let blob = oid(&git.run(&["hash-object", "-w", "--stdin"], &RunOpts { stdin: Some(bytes.to_vec()), ..RunOpts::default() }).unwrap().stdout);
    let input = format!("100644 blob {blob}\tfile\n");
    oid(&git.run(&["mktree"], &RunOpts { stdin: Some(input.into_bytes()), ..RunOpts::default() }).unwrap().stdout)
}
fn oid(bytes: &[u8]) -> Oid { Oid::parse(std::str::from_utf8(bytes).unwrap().trim_end()).unwrap() }
