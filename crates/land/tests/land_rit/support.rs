use gitio::{Git, Oid};
use std::path::{Path, PathBuf};
use testkit::{raw_git, RawGitOpts, TestRepo};

pub const CHANGE_ID: &str = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
pub struct Fixture { pub git: Git, pub common: PathBuf, pub source: Oid, _repo: TestRepo }
impl Fixture {
    /// Commits take their identity from the repository's own config, which TestRepo::new writes.
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap(); let git = Git::new(&repo.path); let at = repo.path.as_path();
        let base_tree = tree(at, b"base\n");
        let base = commit(at, &base_tree, &[], "base\n");
        let source = commit(at, &tree(at, b"zone change\n"), std::slice::from_ref(&base),
            &format!("request change\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Request: task\nMortar-Zone: core\n"));
        // A literal known prior ID makes the trailer expectation independent of random new-ID generation.
        let prior = commit(at, &base_tree, std::slice::from_ref(&base),
            &format!("prior squash\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Zone: core\nMortar-Squash-Of: {base}\n"));
        for (name, tip) in [("refs/heads/main", &base), ("refs/heads/integration", &base),
            ("refs/heads/zone/core", &source), ("refs/mortar/squash/core", &prior)] {
            git_out(at, &["update-ref", name, tip.as_str()], None);
        }
        let common = git.common_dir().unwrap(); Self { git, common, source, _repo: repo }
    }
}
/// Runs one fixture git command in `repo` through testkit, not the gitio under test, and returns its stdout.
pub fn git_out(repo: &Path, args: &[&str], stdin: Option<&[u8]>) -> Vec<u8> {
    raw_git(repo, args, &RawGitOpts { stdin: stdin.map(<[u8]>::to_vec), ..RawGitOpts::default() }).stdout
}
/// The object id a fixture git command prints.
pub fn git_oid(repo: &Path, args: &[&str], stdin: Option<&[u8]>) -> Oid {
    Oid::parse(std::str::from_utf8(&git_out(repo, args, stdin)).unwrap().trim_end()).unwrap()
}
/// A fixture commit of `tree` with `parents` in order and `message` as given.
pub fn commit(repo: &Path, tree: &Oid, parents: &[Oid], message: &str) -> Oid {
    let mut args = vec!["commit-tree", tree.as_str()];
    for parent in parents { args.extend(["-p", parent.as_str()]); }
    git_oid(repo, &args, Some(message.as_bytes()))
}
/// A tree holding one regular file, `file`, with `bytes`.
pub fn tree(repo: &Path, bytes: &[u8]) -> Oid {
    let blob = git_oid(repo, &["hash-object", "-w", "--stdin"], Some(bytes));
    git_oid(repo, &["mktree"], Some(format!("100644 blob {blob}\tfile\n").as_bytes()))
}
