//! NO_RULE_SET and NO_RULE_NEXT: the line and the next step when the config has no `evidence` key, shared by
//! land's and publish's NoRule refusal and by `ccwuji evidence list` (SPEC-land 10 "The rule").
//! Bare consts; the tests of the reports that use them pin them.

/// The config has no evidence rule; a missing key never means "none".
pub const NO_RULE_SET: &str = "no evidence rule is set";

/// Set a rule, or require nothing explicitly (SPEC-land 10's next, word for word).
pub const NO_RULE_NEXT: &str = "set one with ccwuji init --require-land <name> --require-publish <name> --replace, \
                                or --require-none";
