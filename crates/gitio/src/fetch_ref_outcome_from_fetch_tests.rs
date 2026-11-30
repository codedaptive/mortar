use ccvcslib::FetchOutcome;

use crate::fetch_ref_outcome_from_fetch::fetch_ref_outcome_from_fetch;
use crate::FetchRefOutcome;

#[test]
fn converts_fetch_outcomes() {
    let cases = [
        ("fetched", FetchOutcome::Fetched, FetchRefOutcome::Fetched),
        ("missing source", FetchOutcome::MissingSource, FetchRefOutcome::MissingSource),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(fetch_ref_outcome_from_fetch(outcome), expected, "{name}");
    }
}
