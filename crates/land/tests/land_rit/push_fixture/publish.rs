use super::{with_lock, Prepared, ACTOR};
use crate::owed_ops::refs;
use gitio::Git;
use land::PublishAnswer;

impl Prepared {
    pub fn publish(&self, git: &Git) -> PublishAnswer {
        with_lock(self, || { oplog::recover(git, &self.f.common).unwrap(); land::publish(git, &refs(), ACTOR) })
    }
}
