//! The publish ZITs' throwaway repositories: a local repository with a base commit on `main` and `integration`, and
//! a bare remote `origin` (inside a second TestRepo's directory, removed with it) whose `main` is the base. Trees,
//! commits, squashes and the other clone's push are made with plain git and a fixed identity and date, never with
//! land's own code; land's commits take the identity set in the local repository's config when the environment names
//! none. A push intent left open is opened by hand through oplog's open_remote_intent, and the push it stands for made with plain git.
//! The plain git is plain_git's; git_env is named here for kills.rs, repeats.rs and status.rs, which import it from
//! the fixture.

use crate::plain_git::{commit, plain, set_identity, tree};
pub use crate::plain_git::git_env;
use gitio::{Git, Oid};
use land::{land_batch, BatchLandAnswer, LandRefs, Squash};
use oplog::{
    open_remote_intent, read_marked_log, ChangeId, MarkedRecord, Op, OpPhase, OpResult, RefMove, RemoteIntentOutcome,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use testkit::TestRepo;

/// What someone else pushes on top of the squash: the squash's files plus o.txt.
pub const PAST_SQUASH_FILES: [(&str, &str); 3] = [("a.txt", "base\n"), ("o.txt", "other\n"), ("s.txt", "squash\n")];
/// The change ID of the squash in every case.
pub const ID_A: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
/// The actor every case's own land and publish record.
pub const ACTOR: &str = "zit@host";
/// The base commit's only file.
pub const BASE_FILES: [(&str, &str); 1] = [("a.txt", "base\n")];
/// A squash on the base adding s.txt.
pub const SQUASH_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("s.txt", "squash\n")];
/// What someone else pushes onto the remote's main: the base plus o.txt.
pub const OTHER_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("o.txt", "other\n")];
/// The squash ref of the zone named in every squash's Mortar-Zone trailer.
pub const SQUASH_REF: &str = "refs/mortar/squash/land";
/// The op id of the push intent a case opens by hand; new_op_id never makes this form.
pub const OPEN_PUSH_OP_ID: &str = "zit-open-push";

pub struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub common: PathBuf,
    /// The first commit, where local `main` and `integration` and the remote's `main` start.
    pub base: Oid,
    /// Holds the bare remote and the other clone; removed with them.
    pub elsewhere: TestRepo,
    /// The bare remote's git.
    pub remote: Git,
}

pub fn refs() -> LandRefs {
    LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    }
}

/// The one-landing form for zone `land`, written out independently of the state writer.
pub fn state_text(id: &str, squash: &Oid, origin: &Oid, integration: &Oid) -> String {
    format!(
        "{{\"change_id\":\"{id}\",\"zone\":\"land\",\"squash\":\"{squash}\",\
         \"origin_at_start\":\"{origin}\",\"integration\":\"{integration}\"}}\n"
    )
}

/// Plain git in `path`, its output dropped.
fn run(path: &Path, args: &[&str]) {
    plain(path, args, &[]);
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &BASE_FILES), &[], "base\n");
        let elsewhere = TestRepo::new().unwrap();
        let bare = elsewhere.path.join("remote.git");
        run(&elsewhere.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()]);
        let remote = Git::new(&bare);
        let fixture = Fixture { common: repo.path.join(".git"), repo, git, base, elsewhere, remote };
        fixture.set_ref("refs/heads/main", &fixture.base);
        fixture.set_ref("refs/heads/integration", &fixture.base);
        run(&fixture.repo.path, &["remote", "add", "origin", bare.to_str().unwrap()]);
        run(&fixture.repo.path, &["push", "origin", "refs/heads/main:refs/heads/main"]);
        fixture
    }

    /// A fixture whose squash of zone `land` on the base was landed by land_batch (a fast-forward of integration) and
    /// whose squash ref holds it, as the squash step leaves it.
    pub fn landed() -> (Self, Squash) {
        let fx = Fixture::new();
        let squash = fx.squash(&fx.base, &SQUASH_FILES);
        fx.set_ref(SQUASH_REF, &squash.commit);
        assert_eq!(
            land_batch(&fx.git, &refs(), &squash, ACTOR).unwrap(),
            BatchLandAnswer::Landed { integration: squash.commit.clone() }
        );
        (fx, squash)
    }

    pub fn set_ref(&self, refname: &str, commit: &Oid) {
        run(&self.repo.path, &["update-ref", refname, commit.as_str()]);
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }

    /// The remote's `main`, read in the bare repository itself.
    pub fn remote_main(&self) -> Option<Oid> {
        self.remote.read_ref("refs/heads/main").unwrap()
    }

    /// A squash of zone `land` on `parent` holding `files`, its message carrying the Mortar trailers.
    pub fn squash(&self, parent: &Oid, files: &[(&str, &str)]) -> Squash {
        let message = format!(
            "land: squash of r1\n\nMortar-Change-Id: {ID_A}\nMortar-Zone: land\nMortar-Request: r1\n"
        );
        Squash {
            commit: commit(&self.git, &tree(&self.git, files), std::slice::from_ref(parent), &message),
            change_id: ChangeId::parse(ID_A).unwrap(),
            source: parent.clone(),
            requests: vec!["r1".to_string()],
        }
    }

    /// Someone else: a second clone of the remote commits OTHER_FILES on the base and pushes it onto the remote's
    /// `branch`. Returns that commit, X.
    pub fn someone_else_pushes(&self, branch: &str) -> Oid {
        self.someone_else_pushes_on(&self.base, &OTHER_FILES, branch)
    }

    /// Someone else: a second clone of the remote commits `files` on `parent` (already on the remote) and pushes it
    /// onto the remote's `branch`. Returns that commit.
    pub fn someone_else_pushes_on(&self, parent: &Oid, files: &[(&str, &str)], branch: &str) -> Oid {
        let clone = self.elsewhere.path.join("other");
        let bare = self.remote.repo.to_str().unwrap();
        run(&self.elsewhere.path, &["clone", "--quiet", bare, clone.to_str().unwrap()]);
        let other = Git::new(&clone);
        let moved = commit(&other, &tree(&other, files), std::slice::from_ref(parent), "other\n");
        run(&clone, &["push", "origin", &format!("{moved}:refs/heads/{branch}")]);
        moved
    }

    /// Installs `script` as the bare remote's executable pre-receive hook.
    pub fn install_pre_receive(&self, script: &str) {
        let hook = self.remote.repo.join("hooks").join("pre-receive");
        std::fs::write(&hook, script).unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The text of `<common>/mortar/landing.json`, or None when there is none.
    pub fn landing_json(&self) -> Option<String> {
        std::fs::read_to_string(self.common.join("mortar").join("landing.json")).ok()
    }

    /// Opens publish's push intent for the move of the remote's main from the base to `new`, marked with the remote
    /// `origin`, as a publish killed after opening it leaves it.
    pub fn open_push_intent(&self, new: &Oid) {
        let op = Op {
            op_id: OPEN_PUSH_OP_ID.to_string(),
            // Duplicates publish_push_op's key form (pub(crate) in land): the key a later publish looks for.
            key: format!("publish-push:origin:refs/heads/main:{}:{new}", self.base),
            kind: "publish-push".to_string(),
            actor: ACTOR.to_string(),
            reason: "publish-push opened by the fixture".to_string(),
            at: 946_684_800,
            moves: vec![RefMove {
                refname: "refs/heads/main".to_string(),
                old: Some(self.base.clone()),
                new: new.clone(),
            }],
        };
        let outcome = open_remote_intent(&self.git, &self.common, &op, "origin").unwrap();
        assert!(matches!(outcome, RemoteIntentOutcome::Opened(_)), "{outcome:?}");
    }

    /// Pushes `commit` from the local repository onto the remote's main with plain git, outside any op.
    pub fn push_remote_main(&self, commit: &Oid) {
        run(&self.repo.path, &["push", "origin", &format!("{commit}:refs/heads/main")]);
    }

    /// The op log's publish-push records, in log order, with their remote marks.
    pub fn push_records(&self) -> Vec<MarkedRecord> {
        read_marked_log(&self.common)
            .unwrap()
            .records
            .into_iter()
            .filter(|marked| marked.record.kind == "publish-push")
            .collect()
    }

    /// The op log's publish-push records in log order: phase, result and remote mark.
    pub fn push_log(&self) -> Vec<(OpPhase, Option<OpResult>, Option<String>)> {
        self.push_records()
            .into_iter()
            .map(|marked| (marked.record.phase, marked.record.result, marked.remote))
            .collect()
    }
}
