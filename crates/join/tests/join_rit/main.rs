//! Public resolve through gitio and real git: join's own refusals of unusable conflicted paths (naming the path,
//! with no tree or ref written), a real tree at a conflicted path passed on as JoinRunError::Git, and restore and
//! its pre-check after a real resolve, oplog undo and a resolve killed after its ref transaction.
//! RIT only: no unit/ZIT target is included. Each parent owns a disposable TestRepo; fixtures build it with
//! testkit's raw git. State fixtures are literal on-disk reader inputs with real objects/refs, not join's codec.
//! classify and tree_refusals run resolve in-process on every platform and check its outcome. Their shim-trace
//! halves and answer_in_shim (Windows lacks an exec-bit #!/bin/sh git on PATH) and the killed-resolve modules
//! restore_crash and precheck_crash (Windows lacks SIGKILL from sh's kill) are Unix only.

#[path = "../common/mod.rs"]
mod common;
// resolve -> Oplog undo/valued log -> restore_join_state -> resolve, with real Git.
mod restore;
// Windows lacks SIGKILL from sh's kill, read through ExitStatusExt: a killed resolve
#[cfg(unix)]
mod restore_crash;
mod restore_support;
mod precheck;
// Windows lacks SIGKILL from sh's kill, read through ExitStatusExt: a killed resolve
#[cfg(unix)]
mod precheck_crash;
mod classify;
mod support;
mod tree_refusals;
mod caller;
mod tree;
mod commit;
mod git_out;
mod oid;
#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: resolve traced
mod answer_in_shim;
