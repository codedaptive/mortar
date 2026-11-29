use crate::common::{path_with, set_repo_identity, write_path_shim};
use gitio::{Git, Oid, Person, RunOpts};
use join::{JoinAnswer, JoinRunError};
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName};
use std::{fs, path::{Path, PathBuf}};
use testkit::{test_child, TestRepo};

const REQUEST: &str = "refs/heads/requests/rit";
const FILES: [&str; 5] = ["vendor/lib/file", "lib/x", "src/a.rs", "my \"odd\" file.txt", "ok.txt"];

pub(super) struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub tree: Oid,
    pub tip: Oid,
    base: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        set_repo_identity(&repo.path, "RIT Committer", "committer@example.invalid");
        let git = Git::new(&repo.path);
        for name in FILES {
            let path = repo.path.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, format!("keep {name}\n")).unwrap();
        }
        git.run(&["add", "--", "."], &RunOpts::default()).unwrap();
        let tree = oid(&git.run(&["write-tree"], &RunOpts::default()).unwrap().stdout);
        let (author, committer) = (person(AUTHOR), person(COMMITTER));
        let base = git.commit_tree(&tree, &[], "base\n", Some(&author), Some(&committer)).unwrap();
        let tip = git.commit_tree(&tree, std::slice::from_ref(&base), "request\n", Some(&author), Some(&committer)).unwrap();
        git.run(&["update-ref", "refs/heads/main", base.as_str()], &RunOpts::default()).unwrap();
        git.run(&["update-ref", REQUEST, tip.as_str()], &RunOpts::default()).unwrap();
        git.run(&["reset", "--mixed", "main"], &RunOpts::default()).unwrap();
        Self { repo, git, tree, tip, base }
    }

    pub fn state(&self, files: &str, all_files: &str, written: bool) {
        // Controlled literal JSON arrays are supplied by tests; no production encoder is used as an oracle.
        let text = format!(
            "{{\"request_ref\":\"{REQUEST}\",\"request_tip\":\"{}\",\"onto\":\"{}\",\"replayed_tip\":\"{}\",\"commit\":\"{}\",\"tree\":\"{}\",\"remaining\":[],\"files\":{files},\"all_files\":{all_files},\"files_written\":{written},\"rebased_to\":null,\"folder_tree\":null}}\n",
            self.tip, self.base, self.base, self.tip, self.tree,
        );
        fs::write(self.repo.path.join(".git/mortar-join.json"), text).unwrap();
    }

    /// Runs resolve of the fixture's tree in a child whose `git` is a shim, and asserts it answered `expected`.
    /// The shim traces the tree and ref subcommands to `trace()`; with a `reply`, it answers every ls-tree
    /// with that stdout, stderr and exit code instead of real git, so gitio's parsers judge a chosen answer.
    pub fn resolve_in_shim(&self, reply: Option<(&[u8], &[u8], i32)>, expected: JoinRunError) {
        let dir = self.repo.path.join(".git");
        let (stdout, stderr, code) = reply.unwrap_or((b"", b"", 0));
        fs::write(dir.join("reply-out"), stdout).unwrap();
        fs::write(dir.join("reply-err"), stderr).unwrap();
        let shim = write_path_shim(&dir.join("rit-shim"), SHIM);
        let answer = dir.join("rit-answer");
        let output = test_child("support::resolve_worker").unwrap()
            .env("PATH", path_with(&shim))
            .env("JOIN_RIT_TRACE", dir.join("rit-trace")).env("JOIN_RIT_OUT", dir.join("reply-out"))
            .env("JOIN_RIT_ERR", dir.join("reply-err"))
            .env("JOIN_RIT_INJECT", if reply.is_some() { "1" } else { "0" }).env("JOIN_RIT_CODE", code.to_string())
            .env("JOIN_RIT_REPO", &self.repo.path).env("JOIN_RIT_TREE", self.tree.as_str()).env("JOIN_RIT_ANSWER", &answer)
            .output().unwrap();
        assert!(output.status.success(), "resolve worker failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        // A missing answer file means the child ran no worker, so this read fails rather than passing vacuously.
        assert_eq!(fs::read_to_string(&answer).unwrap(), format!("{:?}", Err::<JoinAnswer, _>(expected)));
    }

    pub fn snapshot(&self) -> Vec<Vec<u8>> {
        let mut result = vec![
            self.git.run(&["for-each-ref", "--format=%(refname) %(objectname)"], &RunOpts::default()).unwrap().stdout,
            self.git.run(&["rev-parse", "HEAD"], &RunOpts::default()).unwrap().stdout,
            fs::read(self.repo.path.join(".git/index")).unwrap(),
            fs::read(self.repo.path.join(".git/mortar-join.json")).unwrap(),
            fs::read(oplog::oplog_path(&self.repo.path.join(".git"))).unwrap_or_default(),
        ];
        result.extend(FILES.iter().map(|name| fs::read(self.repo.path.join(name)).unwrap()));
        result
    }

    pub fn unchanged(&self, before: &[Vec<u8>]) {
        assert_eq!(self.snapshot(), before, "state, refs, HEAD, index, log and existing files must survive refusal");
        assert!(!self.repo.path.join(".git/mortar-join.json.tmp").exists());
    }

    pub fn trace(&self) -> String {
        fs::read_to_string(self.repo.path.join(".git/rit-trace")).unwrap_or_default()
    }
}

fn oid(bytes: &[u8]) -> Oid { Oid::parse(std::str::from_utf8(bytes).unwrap().trim_end()).unwrap() }

const AUTHOR: (&str, &str, &str) = ("RIT Author", "author@example.invalid", "1700000000 +0000");
const COMMITTER: (&str, &str, &str) = ("RIT Committer", "committer@example.invalid", "1700000100 +0000");

fn person((name, email, date): (&str, &str, &str)) -> Person {
    Person { name: name.into(), email: email.into(), date: Some(date.into()) }
}

// Real git handles everything except the selected ls-tree answer. The trace proves where resolve stopped,
// including no tree or ref writes on an early refusal.
const SHIM: &str = r#"case "$sub" in
  ls-tree|read-tree|update-index|write-tree|commit-tree|update-ref) printf '%s\n' "$sub" >>"$JOIN_RIT_TRACE" ;;
esac
if [ "$sub" = ls-tree ] && [ "$JOIN_RIT_INJECT" = 1 ]; then
  cat "$JOIN_RIT_OUT"
  cat "$JOIN_RIT_ERR" >&2
  exit "$JOIN_RIT_CODE"
fi
exec "$REAL_GIT" "$@"
"#;

fn resolve(git: &Git, repo: &Path, tree: &Oid) -> Result<JoinAnswer, JoinRunError> {
    let common = repo.join(".git");
    match with_lock(git, &common, &LockName::Join("rit".into()), "join-rit", &KillPidProbe, || {
        oplog::recover(git, &common).map_err(JoinRunError::Oplog)?;
        join::resolve(git, repo, tree, "join-rit")
    }) {
        Ok(answer) => Ok(answer),
        Err(HeldLockError::Work(error)) => Err(error),
        Err(error) => panic!("caller lock: {error:?}"),
    }
}

#[test]
#[ignore = "resolve run by Fixture::resolve_in_shim in a child whose PATH starts with its git shim"]
fn resolve_worker() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let repo = PathBuf::from(var("JOIN_RIT_REPO"));
    let answer = resolve(&Git::new(&repo), &repo, &Oid::parse(&var("JOIN_RIT_TREE")).unwrap());
    fs::write(var("JOIN_RIT_ANSWER"), format!("{answer:?}")).unwrap();
}
