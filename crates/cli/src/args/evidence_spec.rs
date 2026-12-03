//! The verb table's entry for `ccwuji evidence`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

/// Under the land lock: `add` records under it; `list` reads only and takes no lock (run_evidence_list), but a verb has
/// one table entry for both sub-verbs.
pub const EVIDENCE_SPEC: VerbSpec = VerbSpec {
    name: "evidence",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji evidence (add <name> <commit or change ID> [--detail <text>] [--file <path>] | list <commit or \
            change ID>) --actor <name> [--key <operation key>] [--json]",
};
