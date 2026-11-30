use super::{Prepared, ACTOR, MAIN};
use crate::{owed_ops::{locked, raw, refs}, support::Fixture};
use gitio::Git;
use land::{BatchLandAnswer, SquashAnswer};

impl Prepared {
    pub fn new() -> Self {
        let f = Fixture::new(); let base = f.git.read_ref(MAIN).unwrap().unwrap();
        let remote_path = f.git.repo.join("rit3-remote.git");
        raw(&f, &["init", "--bare", "--quiet", remote_path.to_str().unwrap()]);
        raw(&f, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
        raw(&f, &["push", "--quiet", "origin", &format!("{base}:{MAIN}")]);
        let SquashAnswer::Made(squash) = locked(&f, || land::squash_with_commit_hooks(&f.git, &refs(), "core", ACTOR, None)) else {
            panic!("fresh fixture must squash");
        };
        let new = squash.commit.clone();
        assert_eq!(locked(&f, || land::land_batch(&f.git, &refs(), &squash, ACTOR)), BatchLandAnswer::Landed { integration: new.clone() });
        let remote = Git::new(remote_path);
        Self { f, base, new, squash, remote }
    }
}
