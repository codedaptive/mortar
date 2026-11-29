//! The landing ZITs' throwaway repository: a base commit on `main` and `integration`, and helpers that build trees,
//! commits and Squash values with plain git (plain_git) and a fixed identity and date, never with land's own code.
//! Land's commits take the identity set in the repository's config when the environment names none. git_env and tree
//! are plain_git's, named here for kills.rs, which imports them from the fixture.

use crate::plain_git::{commit, plain, set_identity};
pub use crate::plain_git::{git_env, tree};
use gitio::{Git, Oid};
use land::{LandRefs, Squash};
use oplog::ChangeId;
use std::path::PathBuf;
use testkit::TestRepo;

/// The change ID of the first squash in every case.
pub const ID_A: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
/// The change ID of a second squash, in the cases that land or try to land two.
pub const ID_B: &str = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
/// The actor every case's own land and back_out record.
pub const ACTOR: &str = "zit@host";
/// The base commit's only file.
pub const BASE_FILES: [(&str, &str); 1] = [("a.txt", "base\n")];
/// A squash on the base adding s.txt.
pub const SQUASH_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("s.txt", "squash\n")];
/// Origin moved past the base, adding o.txt.
pub const ORIGIN_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("o.txt", "origin\n")];
/// What a merge of SQUASH_FILES into ORIGIN_FILES holds.
pub const MERGED_FILES: [(&str, &str); 3] = [("a.txt", "base\n"), ("o.txt", "origin\n"), ("s.txt", "squash\n")];

pub struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub common: PathBuf,
    /// The first commit, where `main` and `integration` start.
    pub base: Oid,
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

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &BASE_FILES), &[], "base\n");
        let fixture = Fixture { common: repo.path.join(".git"), repo, git, base };
        fixture.set_branch("main", &fixture.base);
        fixture.set_branch("integration", &fixture.base);
        fixture
    }

    pub fn set_branch(&self, name: &str, commit: &Oid) {
        plain(&self.repo.path, &["update-ref", &format!("refs/heads/{name}"), commit.as_str()], &[]);
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }

    /// Moves origin past the base: a commit on the base holding `files`, with `main` and `integration` set to it.
    pub fn move_origin(&self, files: &[(&str, &str)]) -> Oid {
        let tree = tree(&self.git, files);
        let moved = commit(&self.git, &tree, std::slice::from_ref(&self.base), "origin moved\n");
        self.set_branch("main", &moved);
        self.set_branch("integration", &moved);
        moved
    }

    /// A squash of zone `land` on `parent` holding `files`, its message carrying the Mortar trailers.
    pub fn squash(&self, parent: &Oid, files: &[(&str, &str)], id: &str) -> Squash {
        let message = format!(
            "land: squash of r1\n\nMortar-Change-Id: {id}\nMortar-Zone: land\nMortar-Request: r1\n"
        );
        Squash {
            commit: commit(&self.git, &tree(&self.git, files), std::slice::from_ref(parent), &message),
            change_id: ChangeId::parse(id).unwrap(),
            source: parent.clone(),
            requests: vec!["r1".to_string()],
        }
    }

    /// The text of `<common>/mortar/landing.json`, or None when there is none.
    pub fn landing_json(&self) -> Option<String> {
        std::fs::read_to_string(self.common.join("mortar").join("landing.json")).ok()
    }
}
