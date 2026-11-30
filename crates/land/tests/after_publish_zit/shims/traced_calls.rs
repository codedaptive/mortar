use std::path::Path;

/// Separates one logged argument from the next: a byte no git argument in these cases holds.
const SEPARATOR: char = '\u{1f}';

/// The argument lists tracer logged, one per run in run order; empty when nothing ran.
pub fn traced_calls(log: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let call = |line: &str| line.split_terminator(SEPARATOR).map(str::to_string).collect();
    text.lines().map(call).collect()
}
