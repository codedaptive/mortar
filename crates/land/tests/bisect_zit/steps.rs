//! The bisect cases' shared steps, included by the bisect_zit and validation targets: the refs, the check.sh
//! command and the time limit bisect runs with, and the checks that no probe or git bisect state is left behind.

use std::time::Duration;

use crate::history::{run, History};
use gitio::Git;
use land::{bisect, BisectError, BisectReport, LandRefs, TestCommand};

pub const LIMIT: Duration = Duration::from_secs(60);

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn check_script() -> TestCommand {
    TestCommand { program: "/bin/sh".into(), args: vec!["check.sh".into()] }
}

/// Runs bisect from `landings[last_pass]` to L5 with `command`.
pub fn bisect_in(history: &History, last_pass: usize, command: &TestCommand) -> Result<BisectReport, BisectError> {
    let git = Git::new(&history.repo.path);
    bisect(&git, &refs(), &history.landings[last_pass], &history.landings[5], command, LIMIT)
}

/// The repository's own worktree is the only one, and no git bisect state was written.
pub fn assert_clean(history: &History) {
    let path = &history.repo.path;
    let list = run(path, &["worktree", "list", "--porcelain"]);
    assert_eq!(list.lines().filter(|line| line.starts_with("worktree ")).count(), 1, "{list}");
    assert_eq!(run(path, &["for-each-ref", "refs/bisect"]), "");
    let bisect_files = std::fs::read_dir(path.join(".git"))
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().file_name().to_string_lossy().starts_with("BISECT_"))
        .count();
    assert_eq!(bisect_files, 0);
}

/// Every probe's folder is gone, and the repository is clean.
pub fn assert_probes_removed(history: &History, report: &BisectReport) {
    assert!(!report.probes.is_empty());
    for probe in &report.probes {
        assert!(!probe.folder.exists(), "{} still exists", probe.folder.display());
    }
    assert_clean(history);
}
