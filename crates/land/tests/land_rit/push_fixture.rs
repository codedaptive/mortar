//! Fixtures: public Land producers joined to real Gitio/Oplog and a disposable bare origin; publish children run
//! with the push kill shim first on PATH, whose counter counts their pushes.
//! Existing support owns/removes the whole repository, including this fixture's nested remote and shims.
use crate::{owed_ops::{locked, raw, refs}, support::Fixture};
use gitio::{Git, Oid};
use land::{BatchLandAnswer, PublishAnswer, Squash, SquashAnswer};
use oplog::{KillPidProbe, LockName, MarkedRecord};
use std::{fmt::Debug, path::PathBuf};

mod child;
mod kill_shim;
mod publish_in_child;
mod push_count;

pub const ACTOR: &str = "land-rit-3";
pub const MAIN: &str = "refs/heads/main";
pub const ZONE: &str = "refs/heads/zone/core";
pub const SQUASH: &str = "refs/mortar/squash/core";
/// The prefix of the stdout line on which rit_publish_worker prints its answer.
pub const ANSWER: &str = "rit3-publish-answer: ";
pub struct Prepared { pub f: Fixture, pub base: Oid, pub new: Oid, pub squash: Squash, pub remote: Git }
impl Prepared {
    pub fn new() -> Self {
        let f = Fixture::new(); let base = f.git.read_ref(MAIN).unwrap().unwrap();
        let remote_path = f.git.repo.join("rit3-remote.git");
        raw(&f, &["init", "--bare", "--quiet", remote_path.to_str().unwrap()]);
        raw(&f, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
        raw(&f, &["push", "--quiet", "origin", &format!("{base}:{MAIN}")]);
        let SquashAnswer::Made(squash) = locked(&f, || land::squash_with_hooks(&f.git, &refs(), "core", ACTOR, None)) else {
            panic!("fresh fixture must squash");
        };
        let new = squash.commit.clone();
        assert_eq!(locked(&f, || land::land_batch(&f.git, &refs(), &squash, ACTOR)), BatchLandAnswer::Landed { integration: new.clone() });
        let remote = Git::new(remote_path);
        Self { f, base, new, squash, remote }
    }
    pub fn batch() -> Self {
        let mut p = Self::new(); let tree = p.f.git.commit_info(&p.new).unwrap().tree;
        let commit = p.f.git.commit_tree(&tree, std::slice::from_ref(&p.new),
            "second squash\n\nMortar-Change-Id: llllllllllllllllllllllllllllllll\nMortar-Zone: second\n", None, None).unwrap();
        let squash = Squash { commit: commit.clone(), change_id: oplog::ChangeId::parse(crate::batch_fixture::IDS[1]).unwrap(),
            source: p.f.source.clone(), requests: vec![] };
        raw(&p.f, &["update-ref", "refs/mortar/squash/second", commit.as_str()]);
        assert_eq!(locked(&p.f, || land::land_batch(&p.f.git, &refs(), &squash, ACTOR)),
            land::BatchLandAnswer::Landed { integration: commit.clone() });
        p.new = commit; p
    }
    pub fn publish(&self, git: &Git) -> PublishAnswer {
        with_lock(self, || { oplog::recover(git, &self.f.common).unwrap(); land::publish(git, &refs(), ACTOR) })
    }
    pub fn remote_tip(&self) -> Option<Oid> { self.remote.read_ref(MAIN).unwrap() }
    pub fn state(&self) -> PathBuf { self.f.common.join("mortar/landing.json") }
    pub fn pushes(&self) -> Vec<MarkedRecord> {
        oplog::read_marked_log(&self.f.common).unwrap().records.into_iter()
            .filter(|m| m.record.kind == "publish-push").collect()
    }
    /// An actual external push. Keeping the parent's tree avoids an unrelated merge-conflict question.
    pub fn foreign_push_on(&self, parent: &Oid) -> Oid {
        let tree = self.f.git.commit_info(parent).unwrap().tree;
        let next = self.f.git.commit_tree(&tree, std::slice::from_ref(parent), "external actor\n", None, None).unwrap();
        raw(&self.f, &["push", "--quiet", "origin", &format!("{next}:{MAIN}")]); next
    }
    pub fn assert_finished(&self, remote: &Oid) {
        assert_eq!(self.f.git.read_ref(MAIN).unwrap(), Some(self.new.clone()));
        assert_eq!(self.f.git.read_ref("refs/heads/integration").unwrap(), Some(self.new.clone()));
        assert_eq!(self.remote_tip(), Some(remote.clone()));
        assert!(!self.state().exists()); assert_eq!(self.f.git.read_ref(SQUASH).unwrap(), None);
    }
    pub fn assert_inert_repeat(&self) {
        let log = oplog::read_marked_log(&self.f.common).unwrap().records;
        let pushes = self.push_count(); let remote = self.remote_tip();
        let before_refs = self.f.git.list_refs("").unwrap();
        self.publish_in_child(Ok(PublishAnswer::NothingToPublish));
        assert_eq!(self.f.git.list_refs("").unwrap(), before_refs); assert!(!self.state().exists());
        assert_eq!(oplog::read_marked_log(&self.f.common).unwrap().records, log);
        assert_eq!(self.push_count(), pushes); assert_eq!(self.remote_tip(), remote);
    }
}
pub fn with_lock<T, E: Debug>(p: &Prepared, work: impl FnOnce() -> Result<T, E>) -> T {
    oplog::with_lock(&p.f.git, &p.f.common, &LockName::Land, "rit3-lock", &KillPidProbe, work).unwrap()
}
