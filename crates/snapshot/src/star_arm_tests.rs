use crate::star_arm::star_arm;
use crate::wild::Wild::{self, AbortAll, AbortToStarStar, Match, NoMatch};

/// Every answer against both match_slash and at_slash, with what the loop does: a NoMatch at a `/` under a single
/// `*` aborts to the `**` above; any other NoMatch tries on; AbortToStarStar under `**` tries on; the rest end it.
const ROWS: [(Wild, bool, bool, Option<Wild>); 16] = [
    (NoMatch, false, true, Some(AbortToStarStar)),
    (NoMatch, false, false, None),
    (NoMatch, true, true, None),
    (NoMatch, true, false, None),
    (AbortToStarStar, true, true, None),
    (AbortToStarStar, true, false, None),
    (AbortToStarStar, false, true, Some(AbortToStarStar)),
    (AbortToStarStar, false, false, Some(AbortToStarStar)),
    (Match, false, false, Some(Match)),
    (Match, false, true, Some(Match)),
    (Match, true, false, Some(Match)),
    (Match, true, true, Some(Match)),
    (AbortAll, false, false, Some(AbortAll)),
    (AbortAll, false, true, Some(AbortAll)),
    (AbortAll, true, false, Some(AbortAll)),
    (AbortAll, true, true, Some(AbortAll)),
];

#[test]
fn star_arm_ends_or_continues_the_loop_per_answer() {
    let wrong: Vec<String> = ROWS
        .iter()
        .filter(|&&(answer, match_slash, at_slash, expected)| star_arm(answer, match_slash, at_slash) != expected)
        .map(|(answer, match_slash, at_slash, expected)| {
            format!("answer {answer:?}, match_slash {match_slash}, at_slash {at_slash}: expected {expected:?}")
        })
        .collect();
    assert!(wrong.is_empty(), "rows wrong:\n{}", wrong.join("\n"));
}
