// Unix only: the count is kept by the verb kill shim, a #!/bin/sh script run as `git`, which
// Windows cannot do (it runs only git.exe).
#![cfg(unix)]

use std::fs;
use std::process::Command;
use testkit::{read_git_path_verb_kill_count, write_git_path_verb_kill_shim, KillPoint, TestRepo};

#[test]
fn read_git_path_verb_kill_count_counts_only_the_shim_verb() {
    let repo = TestRepo::new().unwrap();
    let folder = repo.path.join("shim");
    fs::create_dir(&folder).unwrap();
    let shim = write_git_path_verb_kill_shim(&folder, "rev-parse", 3, KillPoint::Before).unwrap();
    assert_eq!(read_git_path_verb_kill_count(&folder).unwrap(), 0);
    // Two rev-parse calls, below the kill at the third, among two calls the shim must not count.
    for args in [
        &["--version"][..],
        &["rev-parse", "--git-dir"][..],
        &["check-ref-format", "--allow-onelevel", "rev-parse"][..],
        &["-c", "core.quotePath=false", "rev-parse", "--git-dir"][..],
    ] {
        let mut git = Command::new(&shim);
        git.current_dir(&repo.path).args(args);
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX",
            "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"] {
            git.env_remove(name);
        }
        let output = git.output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    }
    assert_eq!(read_git_path_verb_kill_count(&folder).unwrap(), 2);
}
