//! Fixtures: public Land producers joined to real Gitio/Oplog and a disposable bare origin; publish children run
//! with the push kill shim first on PATH, whose counter counts their pushes (unix only: the kill cases).
//! Existing support owns/removes the whole repository, including this fixture's nested remote and shims.
use crate::support::Fixture;
use gitio::{Git, Oid};
use land::Squash;

mod actor;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod answer;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod assert_finished;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod assert_inert_repeat;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod batch;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod child;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod foreign_push_on;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod kill_shim;
mod main;
mod new;
mod publish;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod publish_in_child;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod push_count;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod pushes;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod remote_tip;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod squash;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod state;
mod with_lock;
mod zone;

pub use actor::ACTOR;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
pub use answer::ANSWER;
pub use main::MAIN;
// Only the kill cases use it, and Windows lacks a signal and a git shim script.
#[cfg(unix)]
pub use squash::SQUASH;
pub use with_lock::with_lock;
pub use zone::ZONE;

// Windows lacks a signal and a git shim script, so it runs no kill case: there only after_publish_ops reads a
// Prepared, and base, squash and remote go unread.
#[cfg_attr(not(unix), allow(dead_code))]
pub struct Prepared { pub f: Fixture, pub base: Oid, pub new: Oid, pub squash: Squash, pub remote: Git }
