//! Where the built `ccwuji` binary is. Covered by the shell step (steps/shell.rs), which runs it by name through
//! World::ccwuji on every drive, from cargo's build output folder that world_bin_path puts on PATH.

use std::path::Path;

use super::World;

impl World {
    /// The `ccwuji` binary cargo built for this test target, its one bin.
    pub fn ccwuji_bin() -> &'static Path {
        Path::new(env!("CARGO_BIN_EXE_ccwuji"))
    }
}
