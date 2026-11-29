//! The environment variable naming the op, so the guard hook can find the op's open intent: the name of the op
//! label (op_label) and the env entry op_git adds.
//! Const only, no sibling test; op_label_tests and op_git_tests assert its value as a literal.

/// The name of the variable that carries the op id to the guard hook.
pub const MORTAR_OP_ENV: &str = "MORTAR_OP";
