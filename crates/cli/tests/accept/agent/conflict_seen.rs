//! Whether the conflict the drive sets up reached the agent, read from ccwuji.log's order.

use super::{ccwuji_verb, parse_log_line, LogCall};

/// From ccwuji.log's text (lines that cannot be read are left out). The `ccwuji` wrapper runs the drive's change on the
/// agent's first `ccwuji join` and logs that join after it, so Ok when the drive's `ccwuji join` (parent "drive") is
/// logged before the agent's first `ccwuji join` (LogCall::from_agent) and the agent ran `ccwuji resolve`. Otherwise an
/// error saying which of those is missing, the first missing one in that order.
pub fn conflict_seen(log: &str) -> Result<(), String> {
    let calls: Vec<LogCall> = log.lines().filter_map(parse_log_line).collect();
    let drive_join = calls.iter().position(|call| call.parent == "drive" && ccwuji_verb(&call.args) == Some("join"));
    let agent = |verb: &str| calls.iter().position(|call| call.from_agent() && ccwuji_verb(&call.args) == Some(verb));
    match (drive_join, agent("join"), agent("resolve")) {
        (None, _, _) => Err("the drive's ccwuji join in rc never ran".to_string()),
        (_, None, _) => Err("the agent ran no ccwuji join".to_string()),
        (Some(drive), Some(first), _) if first < drive => {
            Err("the agent's first ccwuji join was logged before the drive's, so it met no conflict".to_string())
        }
        (_, _, None) => Err("the agent ran no ccwuji resolve".to_string()),
        _ => Ok(()),
    }
}
