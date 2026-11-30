//! Fixture::answer_in_shim: runs resolve in a child whose PATH starts with a tracing git shim.

use super::support::Fixture;
use std::fs;
use testkit::{path_with_first, test_child, write_git_path_shim};

// Real git answers every call. The trace names each tree or ref subcommand once per call, proving where resolve
// stopped, including no tree or ref writes on an early refusal.
const SHIM: &[u8] = br#"for verb in ls-tree read-tree update-index write-tree commit-tree update-ref; do
  if has_arg "$verb" "$@"; then printf '%s\n' "$verb" >>"$JOIN_RIT_TRACE"; break; fi
done
exec "$real_git" "$@"
"#;

impl Fixture {
    /// Runs resolve of the fixture's tree in a child whose PATH starts with a shim that traces the tree and ref
    /// subcommands to `trace()` and runs real git for every call; returns the child's answer as `{:?}` text.
    pub fn answer_in_shim(&self) -> String {
        let dir = self.repo.path.join(".git");
        let shim = dir.join("rit-shim");
        fs::create_dir_all(&shim).unwrap();
        write_git_path_shim(&shim, SHIM).unwrap();
        let answer = dir.join("rit-answer");
        let output = test_child("support::resolve_worker").unwrap()
            .env("PATH", path_with_first(&shim)).env("JOIN_RIT_TRACE", dir.join("rit-trace"))
            .env("JOIN_RIT_REPO", &self.repo.path).env("JOIN_RIT_TREE", self.tree.as_str()).env("JOIN_RIT_ANSWER", &answer)
            .output().unwrap();
        assert!(output.status.success(), "resolve worker failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        // A missing answer file means the child ran no worker, so this read fails rather than passing vacuously.
        fs::read_to_string(&answer).unwrap()
    }
}
