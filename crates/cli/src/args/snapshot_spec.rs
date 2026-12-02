//! The verb table's entry for `ccwuji snapshot`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const SNAPSHOT_SPEC: VerbSpec = VerbSpec {
    name: "snapshot",
    kind: VerbKind::Harness,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji snapshot --actor <name> [--key <operation key>] [--json]",
};
