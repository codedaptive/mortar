//! op_label: the operation label naming an op, MORTAR_OP=<op id>, so the guard hook can match a ref move or a
//! push to the op's open intent. apply_with_values passes it to its ref transaction (update_refs_labelled); a
//! caller's push inside an open intent passes it to push_labelled: write the intent (intent_record,
//! append_op_record), push with the label, then close (close_record).

use gitio::OperationLabel;

use super::MORTAR_OP_ENV;

/// The label `MORTAR_OP=<op_id>` for a labelled git write.
pub fn op_label(op_id: &str) -> OperationLabel {
    OperationLabel {
        name: MORTAR_OP_ENV.to_string(),
        value: op_id.to_string(),
    }
}
