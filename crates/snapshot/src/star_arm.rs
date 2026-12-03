//! star_arm: what wildmatch's `*` loop does with the answer at one text position. Its tests are in
//! star_arm_tests.rs.

use crate::wild::Wild;

/// One try of star's loop at one text position: `answer` is the rest of the pattern against the text from there,
/// `match_slash` whether the run is a `**` standing alone, `at_slash` whether the text byte there is `/`. Some ends
/// the loop with that answer; None tries the next position.
pub(crate) fn star_arm(answer: Wild, match_slash: bool, at_slash: bool) -> Option<Wild> {
    match answer {
        Wild::NoMatch if !match_slash && at_slash => Some(Wild::AbortToStarStar),
        Wild::NoMatch => None,
        Wild::AbortToStarStar if match_slash => None,
        other => Some(other),
    }
}
