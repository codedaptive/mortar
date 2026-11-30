//! Fixtures: public Land producers joined to real Gitio/Oplog and a disposable bare origin; publish children run
//! with the push kill shim first on PATH, whose counter counts their pushes.
//! Existing support owns/removes the whole repository, including this fixture's nested remote and shims.
use crate::support::Fixture;
use gitio::{Git, Oid};
use land::Squash;

mod actor;
mod answer;
mod assert_finished;
mod assert_inert_repeat;
mod batch;
mod child;
mod foreign_push_on;
mod kill_shim;
mod main;
mod new;
mod publish;
mod publish_in_child;
mod push_count;
mod pushes;
mod remote_tip;
mod squash;
mod state;
mod with_lock;
mod zone;

pub use actor::ACTOR;
pub use answer::ANSWER;
pub use main::MAIN;
pub use squash::SQUASH;
pub use with_lock::with_lock;
pub use zone::ZONE;

pub struct Prepared { pub f: Fixture, pub base: Oid, pub new: Oid, pub squash: Squash, pub remote: Git }
