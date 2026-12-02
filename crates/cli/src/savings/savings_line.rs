//! The plain line that opens an answer carrying savings.

use super::{tokens_of, with_thousands, Savings};

/// With B the baseline's tokens and X the output's (tokens_of), N = B - X (0 when X > B) and P = N / B as a
/// percent rounded half up (0 when B is 0; u128 so no product overflows): "[ccwuji] tokens saved ≈ N (P%),
/// estimate", without a trailing newline. N carries thousands separators. The baseline and the output count are
/// not on the line: --json's savings object carries them.
pub fn savings_line(savings: &Savings, output_chars: u64) -> String {
    let baseline = tokens_of(savings.baseline_chars);
    let saved = baseline.saturating_sub(tokens_of(output_chars));
    let percent = match u128::from(baseline) {
        0 => 0,
        b => (u128::from(saved) * 200 + b) / (2 * b),
    };
    format!("[ccwuji] tokens saved ≈ {} ({percent}%), estimate", with_thousands(saved))
}
