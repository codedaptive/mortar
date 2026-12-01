//! Land RITs: public interfaces and cross-kit cases.
//! Real Gitio/Oplog Display/JSON/trailers through public Land APIs; every parent owns a disposable TestRepo.
//! after_publish -> Gitio/Oplog metadata, and actual interrupted publish -> recover/repeat (unix only).
//! after_publish's consumed replay record and zone tip recovered by public Oplog undo/restore.
//! push_kill's ignored entries are subprocesses only; the kill case's parent proves actual SIGKILL and kernel reap,
//! the other two's parents check their answers.
mod support;
mod trailers;
mod guard_codec;
mod guard_installation;
mod check_hooks_path;
mod owed_ops;
mod state_codec;
mod batch_fixture;
mod batch_codec;
mod batch_ops;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod batch_push;
mod after_publish_ops;
mod push_fixture;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod push_kill;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
mod remote_intents;
mod replay_record_recovery;
