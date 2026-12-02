//! op_label: the label is named WUJI_OP and carries the op id given, unchanged.

use gitio::OperationLabel;

use super::op_label;

#[test]
fn op_label_is_wuji_op_carrying_the_op_id_given() {
    let rows = [
        ("op-123", "op-123"),
        ("integration-op-1", "integration-op-1"),
        ("", ""),
    ];
    for (op_id, value) in rows {
        assert_eq!(
            op_label(op_id),
            OperationLabel {
                name: "WUJI_OP".to_string(),
                value: value.to_string(),
            },
            "op id {op_id:?}"
        );
    }
}
