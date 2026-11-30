use super::{refs, LIMIT};
use crate::history::History;
use gitio::Git;
use land::{bisect, BisectError, BisectReport, TestCommand};

/// Runs bisect from `landings[last_pass]` to L5 with `command`.
pub fn bisect_in(history: &History, last_pass: usize, command: &TestCommand) -> Result<BisectReport, BisectError> {
    let git = Git::new(&history.repo.path);
    bisect(&git, &refs(), &history.landings[last_pass], &history.landings[5], command, LIMIT)
}
