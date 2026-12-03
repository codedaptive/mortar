//! The one op of the refs step, built from its planned moves.

use super::{RENAME_REFS_KIND, RENAME_REFS_REASON};
use crate::store::{Op, RefMove};

/// Kind `rename-refs`, by `actor`, reason RENAME_REFS_REASON. The key is `rename-refs:` and each deleted ref's
/// `name=oid` joined with `,` in move order, so the same plan repeated has the same key and apply's done lookup
/// makes the repeat safe.
pub(crate) fn rename_refs_op(moves: Vec<RefMove>, op_id: String, at: u64, actor: &str) -> Op {
    let olds: Vec<String> = moves
        .iter()
        .filter_map(|m| m.old.as_ref().map(|oid| format!("{}={}", m.refname, oid.as_str())))
        .collect();
    Op {
        op_id,
        key: format!("rename-refs:{}", olds.join(",")),
        kind: RENAME_REFS_KIND.to_string(),
        actor: actor.to_string(),
        reason: RENAME_REFS_REASON.to_string(),
        at,
        moves,
    }
}
