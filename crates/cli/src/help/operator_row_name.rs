//! operator_row_name: the name of the program help's `help operator` row.
//! No sibling test: a test of a const against its own value could not fail. find_help_entry_tests (no verb named
//! help operator) and help_groups_tests (the setup group's rows) prove its use.

/// The name of the operator's row: listed in the program help, but no verb, so find_help_entry skips it.
pub const OPERATOR_ROW_NAME: &str = "help operator";
