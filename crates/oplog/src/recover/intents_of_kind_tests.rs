//! intents_of_kind: keeps only the intents of exactly the kind asked for, in the order given.

use super::intents_of_kind;
use crate::store::{OpPhase, OpRecord, ValuedRecord};

fn intent(op_id: &str, kind: &str) -> ValuedRecord {
    ValuedRecord {
        record: OpRecord {
            op_id: op_id.to_string(),
            key: format!("key-{op_id}"),
            kind: kind.to_string(),
            actor: "agent-a".to_string(),
            reason: "a reason".to_string(),
            at: 1763030400,
            phase: OpPhase::Intent,
            moves: vec![],
            result: None,
        },
        values: vec![],
    }
}

#[test]
fn intents_of_kind_keeps_only_that_kind_in_order() {
    let rows: Vec<(&str, Vec<ValuedRecord>, &str, Vec<&str>)> = vec![
        ("empty input", vec![], "rename-refs", vec![]),
        (
            "none of the kind",
            vec![intent("op-1", "land"), intent("op-2", "join-rebase")],
            "rename-refs",
            vec![],
        ),
        (
            "some among others keep log order",
            vec![
                intent("op-1", "rename-refs"),
                intent("op-2", "land"),
                intent("op-3", "rename-refs"),
                intent("op-4", "join-rebase"),
                intent("op-5", "rename-refs"),
            ],
            "rename-refs",
            vec!["op-1", "op-3", "op-5"],
        ),
        (
            "a kind that is a prefix of another is kept apart",
            vec![intent("op-1", "rename"), intent("op-2", "rename-refs"), intent("op-3", "rename-refsx")],
            "rename",
            vec!["op-1"],
        ),
    ];
    for (name, intents, kind, want) in rows {
        let got: Vec<String> = intents_of_kind(intents, kind).into_iter().map(|i| i.record.op_id).collect();
        assert_eq!(got, want, "{name}");
    }
}
