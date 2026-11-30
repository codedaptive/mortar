use gitio::{Git, Oid};
use std::path::PathBuf;
use testkit::TestRepo;

pub struct Fixture { pub git: Git, pub common: PathBuf, pub source: Oid, pub(super) _repo: TestRepo }
