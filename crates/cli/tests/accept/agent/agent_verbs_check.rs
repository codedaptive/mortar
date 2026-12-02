//! Step 4's check 4: the agent used only the six verbs, besides help and version calls. Real files: run_agent.rs
//! runs it on every drive with ACCEPT_AGENT set.

use std::fs;
use std::path::Path;

use super::{agent_help_calls, agent_verbs_outside_six, ccwuji_verb, parse_log_line, AgentFiles, AGENT_CHECKS};
use crate::report::Checks;

/// ccwuji.log holds at least one call of the agent's and agent_verbs_outside_six finds none. The calls are read from
/// ccwuji.log rather than the transcript: the wrapper logs every call, while an agent tool's output need not show its
/// commands. The saw text lists the agent's verbs in order ("(none)" for a call naming none), every call outside the
/// six, every help and version call (agent_help_calls), and the transcript's path.
pub fn agent_verbs_check(checks: &mut Checks, files: &AgentFiles, transcript: &Path) {
    let text = match fs::read_to_string(&files.ccwuji_log) {
        Ok(text) => text,
        Err(error) => {
            checks.check(AGENT_CHECKS[4], false, &format!("ccwuji.log unreadable: {error}"));
            return;
        }
    };
    let verbs: Vec<String> = text
        .lines()
        .filter_map(parse_log_line)
        .filter(|call| call.from_agent())
        .map(|call| ccwuji_verb(&call.args).unwrap_or("(none)").to_string())
        .collect();
    let outside = agent_verbs_outside_six(&text);
    let saw = format!(
        "the agent's verbs [{}]; outside the six: [{}]; help and version calls: [{}]; the agent's transcript: {}",
        verbs.join(", "),
        outside.join("; "),
        agent_help_calls(&text).join("; "),
        transcript.display()
    );
    checks.check(AGENT_CHECKS[4], !verbs.is_empty() && outside.is_empty(), &saw);
}
