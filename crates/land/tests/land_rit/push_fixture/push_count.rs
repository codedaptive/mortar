use super::Prepared;
use testkit::read_git_path_verb_kill_count;

impl Prepared {
    /// The pushes counted by the kill shim, the killed push included: one per counter line. Publish children that run
    /// after the kill keep the shim first on PATH, so their pushes count too. After a kill before the push or
    /// after it, the count is 1 either way (the remote tip tells them apart); a fresh attempt after a kill
    /// before the push makes it 2; closing an intent the remote already shows, or answering OriginMoved,
    /// RemoteMissing or NothingToPublish, pushes nothing and leaves it unchanged.
    pub fn push_count(&self) -> usize {
        read_git_path_verb_kill_count(&self.kill_shim()).unwrap()
    }
}
