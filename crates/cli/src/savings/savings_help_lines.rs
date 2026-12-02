//! The lines ccwuji help adds about tokens saved.

const LINES: [&str; 8] = [
    "",
    "Tokens saved: an answer that replaces reading git output opens with a \"[ccwuji] tokens saved\" line,",
    "and its --json carries a \"savings\" object. The number is an upper bound: it counts as if the whole",
    "git output the answer replaces would have been read.",
    "{\"savings_line\": false} in $XDG_CONFIG_HOME/ccwuji/config.json (else ~/.config/ccwuji/config.json)",
    "turns the line off; --json keeps \"savings\".",
    "Only when $CODETEAM_SESSION is set and not empty does each such answer append a line, carrying that session,",
    "to $XDG_STATE_HOME/ccwuji/savings.jsonl (else ~/.local/state/ccwuji/savings.jsonl).",
];

/// An empty line, then what the "[ccwuji] tokens saved" line and the --json "savings" object are, that the number is
/// an upper bound, the switch that turns the line off and its file, and the savings log's file, written only when
/// CODETEAM_SESSION is set and not empty.
pub fn savings_help_lines() -> Vec<String> {
    LINES.iter().map(|line| line.to_string()).collect()
}
