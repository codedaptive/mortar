//! NO_EVIDENCE_REQUIRED: the line land, publish, `ccwuji guard status` and `ccwuji evidence list` give on every
//! answer when the config's evidence rule has both lists empty (SPEC-land 10 "The rule").
//! A bare const; the tests of the reports that add it pin it.

/// The operator's explicit choice to require nothing, said so that it is never taken for a missing rule.
pub const NO_EVIDENCE_REQUIRED: &str = "no evidence required by this repository's rule";
