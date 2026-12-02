//! Runs the built binary as `ccwuji` in the world. Real processes: the shell step (steps/shell.rs) runs
//! `ccwuji init` and `ccwuji log` through it on every drive.

use std::path::Path;

use super::{Ran, World};

impl World {
    /// `ccwuji <args>` in `cwd`, run to the end. `ccwuji` is found by name on the world's PATH (cargo's build output
    /// folder), as an agent's shell finds it.
    pub fn ccwuji(&self, cwd: &Path, args: &[&str]) -> Ran {
        self.command(Path::new("ccwuji"), cwd)
            .args(args)
            .output()
            .map_or_else(|error| Ran::from_error("ccwuji", error), Ran::from_output)
    }
}
