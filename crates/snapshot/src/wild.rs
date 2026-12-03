//! Wild: one step's answer in wildmatch. A declaration only; wildmatch_tests.rs and star_arm_tests.rs cover it.

/// One step's answer, as git's wildmatch.c gives it: the two aborts stop star's loops in wildmatch.rs from trying
/// further text positions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Wild {
    Match,
    NoMatch,
    AbortAll,
    AbortToStarStar,
}
