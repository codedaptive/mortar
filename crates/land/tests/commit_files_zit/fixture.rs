//! The commit_files ZITs' throwaway repositories: a local repository with a base commit on `main` and
//! `integration`, a bare remote `origin` and an integration folder (both inside a second TestRepo's directory). The
//! fixture's own git runs are plain git (plain_git) with a fixed identity and date; land's commits take the identity
//! set in the local repository's config when the environment names none.

use crate::plain_git::{commit, plain, set_identity, tree};
use gitio::{Git, Oid};
use land::{land_batch, BatchLandAnswer, LandRefs, Squash};
use oplog::{oplog_path, read_op_log, ChangeId, OpPhase};
use std::fs;
// Windows lacks an exec bit.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use testkit::TestRepo;

pub const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
pub const ACTOR: &str = "zit@host";
pub const RECEIPT: &str = "validation/r.txt";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

/// Plain git in `git`'s repository; its stdout as text.
pub fn run(git: &Git, args: &[&str]) -> String {
    String::from_utf8(plain(&git.repo, args, &[])).unwrap()
}

pub(crate) fn install_hook(fx: &Fixture, name: &str, script: &str) {
    let hooks = fx.common.join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let path = hooks.join(name);
    fs::write(&path, script).unwrap();
    // Windows lacks an exec bit; git for Windows runs the hook through its own sh.
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

pub struct Fixture {
    /// Read only by the kill cases, which Windows cannot run: it lacks a signal and a git shim script.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub repo: TestRepo,
    /// Holds the bare remote and the integration folder; kept only so they are removed with the fixture.
    _elsewhere: TestRepo,
    pub git: Git,
    pub remote: Git,
    pub common: PathBuf,
    pub folder: PathBuf,
    pub base: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &[("a.txt", "base\n")]), &[], "base\n");
        let elsewhere = TestRepo::new().unwrap();
        let bare = elsewhere.path.join("remote.git");
        plain(&elsewhere.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()], &[]);
        let remote = Git::new(&bare);
        let common = repo.path.join(".git");
        let folder = elsewhere.path.join("integration");
        let fx = Self { repo, _elsewhere: elsewhere, git, remote, common, folder, base };
        for name in ["main", "integration"] {
            run(&fx.git, &["update-ref", &format!("refs/heads/{name}"), fx.base.as_str()]);
        }
        run(&fx.git, &["remote", "add", "origin", bare.to_str().unwrap()]);
        run(&fx.git, &["push", "origin", "refs/heads/main:refs/heads/main"]);
        fx
    }

    pub fn add_folder(&self) -> Git {
        run(&self.git, &["worktree", "add", self.folder.to_str().unwrap(), "integration"]);
        Git::new(&self.folder)
    }

    pub fn landed() -> (Self, Squash, Git) {
        let fx = Self::new();
        let message = format!("land: squash of r1\n\nMortar-Change-Id: {ID}\nMortar-Zone: land\nMortar-Request: r1\n");
        let squash = Squash {
            commit: commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("s.txt", "squash\n")]),
                std::slice::from_ref(&fx.base), &message),
            change_id: ChangeId::parse(ID).unwrap(), source: fx.base.clone(), requests: vec!["r1".into()],
        };
        run(&fx.git, &["update-ref", "refs/mortar/squash/land", squash.commit.as_str()]);
        assert_eq!(land_batch(&fx.git, &refs(), &squash, ACTOR).unwrap(), BatchLandAnswer::Landed { integration: squash.commit.clone() });
        let folder_git = fx.add_folder();
        (fx, squash, folder_git)
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }
    pub fn state(&self) -> Option<String> {
        std::fs::read_to_string(self.common.join("mortar/landing.json")).ok()
    }
    pub fn log(&self) -> Option<Vec<u8>> {
        std::fs::read(oplog_path(&self.common)).ok()
    }
    pub fn phases(&self) -> Vec<OpPhase> {
        read_op_log(&self.common).unwrap().records.into_iter()
            .filter(|r| r.kind == "land-commit-files").map(|r| r.phase).collect()
    }
    pub fn receipt(&self) {
        std::fs::create_dir_all(self.folder.join("validation")).unwrap();
        std::fs::write(self.folder.join(RECEIPT), "receipt\n").unwrap();
    }
    pub fn assert_commit(&self, commit: &Oid, parent: &Oid) {
        assert_eq!(self.git.commit_info(commit).unwrap().parents, vec![parent.clone()]);
        assert_eq!(run(&self.git, &["ls-tree", "-r", "--name-only", commit.as_str()]), "a.txt\ns.txt\nvalidation/r.txt\n");
        for (path, content) in [("a.txt", "base\n"), ("s.txt", "squash\n"), (RECEIPT, "receipt\n")] {
            assert_eq!(run(&self.git, &["show", &format!("{commit}:{path}")]), content);
        }
    }
    pub fn state_text(&self, squash: &Oid, integration: &Oid, pending: Option<&Oid>) -> String {
        let tail = pending.map(|p| format!(",\"pending\":\"{p}\"")).unwrap_or_default();
        format!("{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{squash}\",\"origin_at_start\":\"{}\",\"integration\":\"{integration}\"{tail}}}\n", self.base)
    }
}
