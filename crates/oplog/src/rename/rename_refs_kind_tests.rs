//! RENAME_REFS_KIND: the kind rename_refs_op writes and recover_kind's filter reads.

use super::RENAME_REFS_KIND;

#[test]
fn the_refs_step_kind_is_rename_refs() {
    assert_eq!(RENAME_REFS_KIND, "rename-refs");
}
