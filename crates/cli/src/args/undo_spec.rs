//! The verb table's entry for `ccwuji undo`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const UNDO_SPEC: VerbSpec = VerbSpec {
    name: "undo",
    kind: VerbKind::Agent,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji undo [--key <key>] [--json]",
};
