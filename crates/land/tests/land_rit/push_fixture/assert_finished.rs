use super::{Prepared, MAIN, SQUASH};
use gitio::Oid;

impl Prepared {
    pub fn assert_finished(&self, remote: &Oid) {
        assert_eq!(self.f.git.read_ref(MAIN).unwrap(), Some(self.new.clone()));
        assert_eq!(self.f.git.read_ref("refs/heads/integration").unwrap(), Some(self.new.clone()));
        assert_eq!(self.remote_tip(), Some(remote.clone()));
        assert!(!self.state().exists()); assert_eq!(self.f.git.read_ref(SQUASH).unwrap(), None);
    }
}
