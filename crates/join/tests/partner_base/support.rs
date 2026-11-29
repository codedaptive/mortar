use gitio::{Git, Oid};
use join::{BaseJoinAnswer, JoinRunError, Partner, PartnerMerge, RequestBase};
use oplog::{with_lock, KillPidProbe, LockName};
use std::ffi::OsString;
use testkit::{raw_git, RawGitOpts, TestRepo};

pub const ZONE: &str = "zit-zone";
pub const ZONE_REF: &str = "refs/heads/zone/zit-zone";
pub const P1_REF: &str = "refs/heads/zone/p1";
pub const P2_REF: &str = "refs/heads/zone/p2";
pub const REQUEST_REF: &str = "refs/heads/request/zit";
pub const ACTOR: &str = "partner-base-caller";

pub struct Fixture { pub repo: TestRepo, pub git: Git }

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        Self { repo, git }
    }
    /// Runs fixture git with `stdin`; `index` points it at a scratch index so the folder's own index stays as it is.
    pub fn run(&self, args: &[&str], stdin: Option<&[u8]>, index: bool) -> String {
        let mut opts = RawGitOpts { stdin: stdin.map(<[u8]>::to_vec), ..RawGitOpts::default() };
        if index { opts.env = vec![("GIT_INDEX_FILE".into(), self.repo.path.join(".git/oracle-index").into_os_string())]; }
        String::from_utf8(raw_git(&self.repo.path, args, &opts).stdout).unwrap()
    }
    pub fn oid(&self, args: &[&str], stdin: Option<&[u8]>, index: bool) -> Oid {
        Oid::parse(self.run(args, stdin, index).trim_end()).unwrap()
    }
    pub fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        self.run(&["read-tree", "--empty"], None, true);
        for (path, bytes) in files {
            let blob = self.oid(&["hash-object", "-w", "--stdin"], Some(bytes), false);
            self.run(&["update-index", "--add", "--cacheinfo", "100644", blob.as_str(), path], None, true);
        }
        self.oid(&["write-tree"], None, true)
    }
    pub fn commit(&self, files: &[(&str, &[u8])], parent: Option<&Oid>, message: &str) -> Oid {
        let parents: Vec<Oid> = parent.into_iter().cloned().collect();
        self.commit_tree(&self.tree(files), &parents, message, &[("GIT_COMMITTER_NAME", "Committer"),
            ("GIT_COMMITTER_EMAIL", "committer@example.invalid"), ("GIT_COMMITTER_DATE", "1700000999 +0000")])
    }
    /// `commit-tree` of `tree` on `parents` with `message` on stdin, by the fixture author and the `committer` variables.
    pub fn commit_tree(&self, tree: &Oid, parents: &[Oid], message: &str, committer: &[(&str, &str)]) -> Oid {
        let mut args = vec!["commit-tree", tree.as_str()];
        for parent in parents { args.extend(["-p", parent.as_str()]); }
        let author = [("GIT_AUTHOR_NAME", AUTHOR_NAME), ("GIT_AUTHOR_EMAIL", AUTHOR_EMAIL), ("GIT_AUTHOR_DATE", AUTHOR_DATE)];
        let env = author.iter().chain(committer).map(|(name, value)| (OsString::from(name), OsString::from(value))).collect();
        let out = raw_git(&self.repo.path, &args, &RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, cwd: None });
        Oid::parse(std::str::from_utf8(&out.stdout).unwrap().trim_end()).unwrap()
    }
    pub fn update(&self, name: &str, oid: &Oid) { self.run(&["update-ref", name, oid.as_str()], None, false); }
    pub fn checkout(&self, zone: &Oid, request: &Oid) {
        self.update(ZONE_REF, zone); self.update(REQUEST_REF, request);
        self.run(&["checkout", "--force", "request/zit"], None, false);
    }
    pub fn refs(&self) -> String { self.run(&["for-each-ref", "--format=%(refname) %(objectname)"], None, false) }
    pub fn caller<T>(&self, work: impl FnOnce() -> Result<T, JoinRunError>) -> T {
        let common = self.repo.path.join(".git");
        match with_lock(&self.git, &common, &LockName::Join(ZONE.into()), ACTOR, &KillPidProbe, || {
            oplog::recover(&self.git, &common).map_err(JoinRunError::Oplog)?; work()
        }) {
            Ok(value) => value, Err(other) => panic!("caller: {other:?}"),
        }
    }
    pub fn join(&self, base: &RequestBase) -> BaseJoinAnswer {
        self.caller(|| join::join_on_base(&self.git, &self.repo.path, ZONE, REQUEST_REF, base, ACTOR))
    }
    pub fn merge(&self, zone: &Oid, partners: &[Partner]) -> RequestBase {
        match join::make_partner_merge(&self.git, zone, partners).unwrap() {
            PartnerMerge::Merged(base) => base, other => panic!("expected merge: {other:?}"),
        }
    }
    pub fn state_exists(&self) -> bool { self.repo.path.join(".git/mortar-join.json").exists() }
}

// The author of every fixture commit. Its fixed date makes a partner merge, which takes the zone tip's author as
// author and committer, the same commit in every run.
pub const AUTHOR_NAME: &str = "Author";
pub const AUTHOR_EMAIL: &str = "author@example.invalid";
pub const AUTHOR_DATE: &str = "1700000000 +0530";

pub fn partner(zone: &str, tip: &Oid) -> Partner { Partner { zone: zone.into(), tip: tip.clone() } }

pub struct Scenario { pub f: Fixture, pub zone: Oid, pub p1: Oid, pub base: RequestBase, pub request: Oid }
impl Scenario {
    pub fn new(conflict_own: bool) -> Self {
        let f = Fixture::new();
        let root = f.commit(&[("shared", b"base\n")], None, "root\n");
        let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
        let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n")], Some(&root), "partner\n");
        f.update(P1_REF, &p1);
        let base = f.merge(&zone, &[partner("p1", &p1)]);
        let shared: &[u8] = if conflict_own { b"request\n" } else { b"base\n" };
        let request = f.commit(&[("shared", shared), ("zone", b"own\n"), ("partner", b"p1\n")], Some(&base.base), "own\n");
        f.checkout(&zone, &request);
        Self { f, zone, p1, base, request }
    }
}
