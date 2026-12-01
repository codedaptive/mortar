//! Public resolve through gitio and real git: join's own refusals of unusable conflicted paths (naming the path,
//! with no tree or ref written), a real tree at a conflicted path passed on as JoinRunError::Git, and restore and
//! its pre-check after a real resolve, oplog undo and a resolve killed after its ref transaction.
//! RIT only: no unit/ZIT target is included. Each parent owns a disposable TestRepo; fixtures build it with
//! testkit's raw git. State fixtures are literal on-disk reader inputs with real objects/refs, not join's codec.
//! The tests that run git through a shim script (the refusals and the killed resolve) are Unix only.

#[path = "../common/mod.rs"]
mod common;
// resolve -> Oplog undo/valued log -> restore_join_state -> resolve, with real Git.
mod restore;
// Windows lacks a git shim script that kills its caller (testkit's kill gate): a killed resolve
#[cfg(unix)]
mod restore_crash;
mod restore_support;
mod precheck;
// Windows lacks a git shim script that kills its caller (testkit's kill gate): a killed resolve
#[cfg(unix)]
mod precheck_crash;
#[cfg(unix)] // Windows lacks a git shim script: resolve traced
mod classify;
mod support;
#[cfg(unix)] // Windows lacks a git shim script: resolve traced
mod tree_refusals;
mod caller;
mod tree;
mod commit;
mod git_out;
mod oid;
#[cfg(unix)] // Windows lacks a git shim script: resolve traced
mod answer_in_shim;
