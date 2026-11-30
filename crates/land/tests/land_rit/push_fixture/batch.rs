use super::{Prepared, ACTOR};
use crate::owed_ops::{locked, raw, refs};
use land::Squash;

impl Prepared {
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
}
