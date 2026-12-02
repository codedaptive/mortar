//! savings_line: the number and percent only, each expectation worked out by hand.

use super::{savings_line, Savings};

fn savings(baseline_chars: u64) -> Savings {
    Savings { baseline: "git grep -n over the scope".to_string(), baseline_chars }
}

#[test]
fn the_number_and_percent_only() {
    // B = 540,252 (2,161,007 chars), X = 13,592 (54,368 chars): N = 526,660, 97.48% -> 97%.
    assert_eq!(savings_line(&savings(2_161_007), 54_368), "[ccwuji] tokens saved ≈ 526,660 (97%), estimate");
}

#[test]
fn output_larger_than_baseline_saves_nothing() {
    // B = 1 (4 chars), X = 10 (40 chars).
    assert_eq!(savings_line(&savings(4), 40), "[ccwuji] tokens saved ≈ 0 (0%), estimate");
}

#[test]
fn an_empty_baseline_is_zero_percent() {
    // B = 0, X = 2 (8 chars).
    assert_eq!(savings_line(&savings(0), 8), "[ccwuji] tokens saved ≈ 0 (0%), estimate");
}

#[test]
fn half_a_percent_rounds_up() {
    // B = 200 (800 chars), X = 199 (796 chars): N = 1, 1/200 = 0.5% -> 1%.
    assert_eq!(savings_line(&savings(800), 796), "[ccwuji] tokens saved ≈ 1 (1%), estimate");
}

#[test]
fn below_half_a_percent_rounds_down() {
    // B = 400 (1600 chars), X = 399 (1596 chars): N = 1, 1/400 = 0.25% -> 0%.
    assert_eq!(savings_line(&savings(1600), 1596), "[ccwuji] tokens saved ≈ 1 (0%), estimate");
}

#[test]
fn two_thirds_rounds_to_67() {
    // B = 3 (12 chars), X = 1 (4 chars): N = 2, 2/3 = 66.7% -> 67%.
    assert_eq!(savings_line(&savings(12), 4), "[ccwuji] tokens saved ≈ 2 (67%), estimate");
}

#[test]
fn the_largest_counts_do_not_overflow() {
    // B = 4,611,686,018,427,387,904, X = 0: N = B, 100%.
    let line = savings_line(&savings(u64::MAX), 0);
    assert!(line.starts_with("[ccwuji] tokens saved ≈ 4,611,686,018,427,387,904 (100%)"), "{line}");
}

#[test]
fn no_trailing_newline() {
    assert!(!savings_line(&savings(100), 10).ends_with('\n'));
}
