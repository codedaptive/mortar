//! Real-repository integration joins for oplog apply/recover and filesystem locks, plus the public JSON parser.

#[path = "../support/mod.rs"]
mod support;

mod apply;
mod attribution;
#[cfg(unix)] // SIGKILL: every crash test kills a worker with a signal
mod crash;
mod evidence_refs;
mod json;
mod locks;
mod marked_lines;
mod old_trailers;
mod open_marked_intents;
mod protection;
mod protected_values;
mod takeover_guards;
mod with_lock;
mod undo_restore;
mod recovery;
mod rename_layout;
#[cfg(unix)] // SIGKILL
mod rename_kill;
mod rename_race;
mod ref_names;
mod restore_ref_names;
mod recoverable;
mod refined_recovery;
mod remote_close;
mod remote_close_record;
mod remote_intents;
mod remote_verdict;
mod valued_lines;
mod values;
mod values_recover;
