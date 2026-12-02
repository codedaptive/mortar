//! The verb table's entry for `ccwuji backup`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const BACKUP_SPEC: VerbSpec = VerbSpec {
    name: "backup",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji backup --actor <name> [--key <operation key>] [--json]",
};
