//! Where step 4's wrapper logs are copied. Pure: copy_agent_logs.rs passes it the agent's files and the transcript.

use std::path::{Path, PathBuf};

use super::AgentFiles;

/// The git log, then the ccwuji log: each its name, where it is (files.git_log, files.ccwuji_log) and where its copy
/// goes, beside the transcript as `agent-git.log` and `agent-ccwuji.log`, so the copies outlive the world.
pub fn agent_log_copies(files: &AgentFiles, transcript: &Path) -> [(&'static str, PathBuf, PathBuf); 2] {
    [
        ("git", files.git_log.clone(), transcript.with_file_name("agent-git.log")),
        ("ccwuji", files.ccwuji_log.clone(), transcript.with_file_name("agent-ccwuji.log")),
    ]
}
