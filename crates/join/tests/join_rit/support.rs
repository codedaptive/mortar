use gitio::{Git, Oid};
use join::{JoinAnswer, JoinRunError};
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName};
use std::{ffi::OsString, fs, path::{Path, PathBuf}};
use testkit::{path_with_first, raw_git, test_child, write_git_path_shim, RawGitOpts, TestRepo};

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
        let git = Git::new(&repo.path);
        for name in FILES {
            let path = repo.path.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, format!("keep {name}\n")).unwrap();
        }
        let run = |args: &[&str]| raw_git(&repo.path, args, &RawGitOpts::default()).stdout;
        run(&["add", "--", "."]);
        let tree = oid(&run(&["write-tree"]));
        let base = dated_commit(&repo.path, &tree, None, "base\n");
        let tip = dated_commit(&repo.path, &tree, Some(&base), "request\n");
        run(&["update-ref", "refs/heads/main", base.as_str()]);
        run(&["update-ref", REQUEST, tip.as_str()]);
        run(&["reset", "--mixed", "main"]);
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
    pub fn resolve_in_shim(&self, expected: JoinRunError) {
        assert_eq!(self.answer_in_shim(), format!("{:?}", Err::<JoinAnswer, _>(expected)));
    }

    /// Runs resolve of the fixture's tree in a child whose PATH starts with a shim that traces the tree and ref
    /// subcommands to `trace()` and runs real git for every call; returns the child's answer as `{:?}` text.
    pub fn answer_in_shim(&self) -> String {
        let dir = self.repo.path.join(".git");
        let shim = dir.join("rit-shim");
        fs::create_dir_all(&shim).unwrap();
        write_git_path_shim(&shim, SHIM).unwrap();
        let answer = dir.join("rit-answer");
        let output = test_child("support::resolve_worker").unwrap()
            .env("PATH", path_with_first(&shim)).env("JOIN_RIT_TRACE", dir.join("rit-trace"))
            .env("JOIN_RIT_REPO", &self.repo.path).env("JOIN_RIT_TREE", self.tree.as_str()).env("JOIN_RIT_ANSWER", &answer)
            .output().unwrap();
        assert!(output.status.success(), "resolve worker failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        // A missing answer file means the child ran no worker, so this read fails rather than passing vacuously.
        fs::read_to_string(&answer).unwrap()
    }

    pub fn snapshot(&self) -> Vec<Vec<u8>> {
        let run = |args: &[&str]| raw_git(&self.repo.path, args, &RawGitOpts::default()).stdout;
        let mut result = vec![
            run(&["for-each-ref", "--format=%(refname) %(objectname)"]),
            run(&["rev-parse", "HEAD"]),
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

/// A commit of `tree` with fixed author and committer names, emails and dates, so the fixture's ids repeat.
fn dated_commit(repo: &Path, tree: &Oid, parent: Option<&Oid>, message: &str) -> Oid {
    let mut args = vec!["commit-tree", tree.as_str()];
    if let Some(parent) = parent { args.extend(["-p", parent.as_str()]); }
    let env: Vec<(OsString, OsString)> = [("AUTHOR", AUTHOR), ("COMMITTER", COMMITTER)].into_iter()
        .flat_map(|(role, (name, email, date))| [("NAME", name), ("EMAIL", email), ("DATE", date)]
            .map(|(field, value)| (format!("GIT_{role}_{field}").into(), value.into())))
        .collect();
    let opts = RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, ..RawGitOpts::default() };
    oid(&raw_git(repo, &args, &opts).stdout)
}

// Real git answers every call. The trace names each tree or ref subcommand once per call, proving where resolve
// stopped, including no tree or ref writes on an early refusal.
const SHIM: &[u8] = br#"for verb in ls-tree read-tree update-index write-tree commit-tree update-ref; do
  if has_arg "$verb" "$@"; then printf '%s\n' "$verb" >>"$JOIN_RIT_TRACE"; break; fi
done
exec "$real_git" "$@"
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
#[ignore = "resolve run by Fixture::answer_in_shim in a child whose PATH starts with its git shim"]
fn resolve_worker() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let repo = PathBuf::from(var("JOIN_RIT_REPO"));
    let answer = resolve(&Git::new(&repo), &repo, &Oid::parse(&var("JOIN_RIT_TREE")).unwrap());
    fs::write(var("JOIN_RIT_ANSWER"), format!("{answer:?}")).unwrap();
}
