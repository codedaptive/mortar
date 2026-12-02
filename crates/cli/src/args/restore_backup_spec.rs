//! The verb table's entry for `ccwuji restore-backup`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const RESTORE_BACKUP_SPEC: VerbSpec = VerbSpec {
    name: "restore-backup",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji restore-backup <host> --actor <name> [--key <operation key>] [--json]",
};
