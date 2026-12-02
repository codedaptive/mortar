//! Which verbs run the rename's move before they run (SPEC-oplog "The rename's move": every verb that reads the
//! store, all but help, `--version`, install, uninstall and guard-hook). Help and `--version` never reach run_in;
//! install, uninstall and help are Setup verbs, which read no store, and guard-hook (Hook), which git runs on every
//! ref update, moves nothing.
//! Unit tests: shell/moves_store_tests.

use crate::args::VerbKind;

/// False for Setup and Hook verbs; true for Agent, Harness and ReadOnly verbs.
pub(crate) fn moves_store(kind: VerbKind) -> bool {
    match kind {
        VerbKind::Agent | VerbKind::Harness | VerbKind::ReadOnly => true,
        VerbKind::Setup | VerbKind::Hook => false,
    }
}
