use super::{Prepared, MAIN};
use gitio::Oid;

impl Prepared {
    pub fn remote_tip(&self) -> Option<Oid> { self.remote.read_ref(MAIN).unwrap() }
}
