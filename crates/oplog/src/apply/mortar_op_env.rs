//! The environment variable naming the op, so the guard hook can find the op's open intent: the name of the op
//! label (op_label), which reaches git through gitio's update_refs_labelled and push_labelled.
//! Const only, no sibling test; op_label_tests asserts its value as a literal.

/// The name of the variable that carries the op id to the guard hook.
pub const MORTAR_OP_ENV: &str = "MORTAR_OP";
